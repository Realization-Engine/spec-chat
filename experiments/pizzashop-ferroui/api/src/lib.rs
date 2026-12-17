//! PizzaShop.Api: the routes of decision-pizzashop-rust-realization.spec.md.
//! Every request opens its own SQLite connection on a blocking thread, so
//! the process keeps no order, cart, or session state (ApiStateless).

mod map;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use pizzashop_domain::analytics::{revenue_by_pizza, volume_by_date, DateRange};
use pizzashop_domain::{DomainError, MenuFilter, OrderStatus, Shop};
use pizzashop_infrastructure::{Outbox, PayGate, PayGateMode, Store, SystemClock};
use pizzashop_shared::{self as s, routes};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone)]
struct AppState {
    db: Arc<PathBuf>,
}

pub fn app(db: PathBuf) -> Router {
    Router::new()
        .route(routes::HEALTH, get(|| async { Json(Health { status: "ok" }) }))
        .route(routes::MENU, get(browse_menu))
        .route(routes::PIZZA, get(get_pizza))
        .route(routes::QUOTE, post(quote))
        .route(routes::ORDERS, post(place_order))
        .route(routes::ORDER, get(get_order))
        .route(routes::CANCEL_ORDER, post(cancel_order))
        .route(routes::ADMIN_ORDERS, get(list_orders))
        .route(routes::ADVANCE_ORDER, post(advance_order))
        .route(routes::VOLUME, get(volume))
        .route(routes::REVENUE, get(revenue))
        .route(routes::ADMIN_MENU, get(admin_menu))
        .route(routes::ADMIN_PIZZAS, post(add_pizza))
        .route(routes::ADMIN_PIZZA, put(update_pizza))
        .route(routes::DISABLE_PIZZA, post(disable_pizza))
        .route(routes::PAYGATE, get(get_paygate).put(set_paygate))
        .with_state(AppState { db: Arc::new(db) })
}

pub struct ApiError(StatusCode, String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(s::ErrorDto { error: self.1 })).into_response()
    }
}

impl From<DomainError> for ApiError {
    fn from(error: DomainError) -> Self {
        let status = match &error {
            DomainError::Validation(_) => StatusCode::BAD_REQUEST,
            DomainError::NotFound(_) => StatusCode::NOT_FOUND,
            DomainError::InvalidTransition(_) | DomainError::Payment(_) => StatusCode::CONFLICT,
            DomainError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        ApiError(status, error.to_string())
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;

fn body<T: DeserializeOwned>(payload: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    payload.map(|Json(value)| value).map_err(|rejection| ApiError(StatusCode::BAD_REQUEST, rejection.body_text()))
}

fn require_admin(headers: &HeaderMap) -> Result<(), ApiError> {
    let admin = headers
        .get(routes::ADMIN_HEADER)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    if admin { Ok(()) } else { Err(ApiError(StatusCode::FORBIDDEN, "Admin mode is required.".into())) }
}

/// Runs `work` with a fresh connection and the services wired over it.
async fn with_shop<T, F>(state: &AppState, work: F) -> ApiResult<T>
where
    T: Send + 'static,
    F: FnOnce(&Store, &Shop) -> Result<T, DomainError> + Send + 'static,
{
    let db = state.db.clone();
    tokio::task::spawn_blocking(move || {
        let store = Store::open(db.as_path())?;
        let (payments, notifier) = (PayGate(&store), Outbox(&store));
        let shop = Shop { orders: &store, menu: &store, customers: &store, payments: &payments, notifier: &notifier, clock: &SystemClock };
        work(&store, &shop)
    })
    .await
    .map_err(|error| ApiError(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map(Json)
    .map_err(ApiError::from)
}

fn parse_optional<T>(value: &Option<String>, parse: fn(&str) -> Option<T>) -> Result<Option<T>, DomainError> {
    match value.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        Some(name) => map::enum_in(name, parse).map(Some),
        None => Ok(None),
    }
}

#[derive(Deserialize)]
struct MenuQuery {
    size: Option<String>,
    crust: Option<String>,
    category: Option<String>,
}

async fn browse_menu(State(state): State<AppState>, Query(query): Query<MenuQuery>) -> ApiResult<s::MenuDto> {
    with_shop(&state, move |_, shop| {
        let filter = MenuFilter {
            size: parse_optional(&query.size, pizzashop_domain::PizzaSize::parse)?,
            crust: parse_optional(&query.crust, pizzashop_domain::CrustType::parse)?,
            category: parse_optional(&query.category, pizzashop_domain::ToppingCategory::parse)?,
        };
        Ok(map::menu(&shop.browse_menu(&filter)?))
    })
    .await
}

async fn get_pizza(State(state): State<AppState>, Path(id): Path<u32>) -> ApiResult<s::PizzaDto> {
    with_shop(&state, move |_, shop| Ok(map::pizza(&shop.available_pizza(id)?))).await
}

async fn quote(State(state): State<AppState>, payload: Result<Json<s::ItemRequestDto>, JsonRejection>) -> ApiResult<s::QuoteDto> {
    let request = body(payload)?;
    with_shop(&state, move |_, shop| {
        let item = shop.quote(&map::item_request(&request))?;
        Ok(s::QuoteDto { item_price_cents: item.item_price.cents(), line_total_cents: item.line_total().cents() })
    })
    .await
}

async fn place_order(
    State(state): State<AppState>,
    payload: Result<Json<s::PlaceOrderRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<s::OrderDto>), ApiError> {
    let request = body(payload)?;
    let order = with_shop(&state, move |_, shop| Ok(map::order(&shop.place_order(&map::checkout(&request))?))).await?;
    Ok((StatusCode::CREATED, order))
}

async fn get_order(State(state): State<AppState>, Path(id): Path<u32>) -> ApiResult<s::OrderDto> {
    with_shop(&state, move |_, shop| Ok(map::order(&shop.order(id)?))).await
}

async fn cancel_order(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    payload: Result<Json<s::CancelOrderRequest>, JsonRejection>,
) -> ApiResult<s::OrderDto> {
    let request = body(payload)?;
    with_shop(&state, move |_, shop| Ok(map::order(&shop.cancel_order(id, &request.reason)?))).await
}

#[derive(Deserialize)]
struct StatusQuery {
    status: Option<String>,
}

async fn list_orders(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<StatusQuery>) -> ApiResult<Vec<s::OrderDto>> {
    require_admin(&headers)?;
    with_shop(&state, move |_, shop| {
        let status = parse_optional(&query.status, OrderStatus::parse)?;
        Ok(shop.list_orders(status)?.iter().map(map::order).collect())
    })
    .await
}

async fn advance_order(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<u32>) -> ApiResult<s::OrderDto> {
    require_admin(&headers)?;
    with_shop(&state, move |_, shop| Ok(map::order(&shop.advance_order(id)?))).await
}

#[derive(Deserialize)]
struct RangeQuery {
    from: Option<String>,
    to: Option<String>,
}

impl RangeQuery {
    fn range(&self) -> Result<DateRange, DomainError> {
        match (&self.from, &self.to) {
            (Some(from), Some(to)) => DateRange::parse(from, to),
            _ => Err(DomainError::Validation("Both 'from' and 'to' dates are required.".into())),
        }
    }
}

async fn volume(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<RangeQuery>) -> ApiResult<Vec<s::DailyCountDto>> {
    require_admin(&headers)?;
    with_shop(&state, move |_, shop| {
        let range = query.range()?;
        let orders = shop.list_orders(None)?;
        Ok(volume_by_date(&orders, &range).into_iter().map(|(date, count)| s::DailyCountDto { date, count }).collect())
    })
    .await
}

async fn revenue(State(state): State<AppState>, headers: HeaderMap, Query(query): Query<RangeQuery>) -> ApiResult<Vec<s::RevenueSliceDto>> {
    require_admin(&headers)?;
    with_shop(&state, move |_, shop| {
        let range = query.range()?;
        let orders = shop.list_orders(None)?;
        Ok(revenue_by_pizza(&orders, &range)
            .into_iter()
            .map(|(pizza_name, revenue)| s::RevenueSliceDto { pizza_name, revenue_cents: revenue.cents() })
            .collect())
    })
    .await
}

async fn admin_menu(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<Vec<s::PizzaDto>> {
    require_admin(&headers)?;
    with_shop(&state, move |_, shop| Ok(shop.all_pizzas()?.iter().map(map::pizza).collect())).await
}

async fn add_pizza(
    State(state): State<AppState>,
    headers: HeaderMap,
    payload: Result<Json<s::PizzaDraftDto>, JsonRejection>,
) -> Result<(StatusCode, Json<s::PizzaDto>), ApiError> {
    require_admin(&headers)?;
    let draft = body(payload)?;
    let pizza = with_shop(&state, move |_, shop| Ok(map::pizza(&shop.add_pizza(&map::draft(&draft))?))).await?;
    Ok((StatusCode::CREATED, pizza))
}

async fn update_pizza(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<u32>,
    payload: Result<Json<s::PizzaDraftDto>, JsonRejection>,
) -> ApiResult<s::PizzaDto> {
    require_admin(&headers)?;
    let draft = body(payload)?;
    with_shop(&state, move |_, shop| Ok(map::pizza(&shop.update_pizza(id, &map::draft(&draft))?))).await
}

async fn disable_pizza(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<u32>) -> ApiResult<s::PizzaDto> {
    require_admin(&headers)?;
    with_shop(&state, move |_, shop| Ok(map::pizza(&shop.disable_pizza(id)?))).await
}

fn mode_dto(mode: PayGateMode) -> s::PayGateModeDto {
    s::PayGateModeDto { mode: s::PayGateMode::parse(mode.name()).expect("same mode names") }
}

async fn get_paygate(State(state): State<AppState>, headers: HeaderMap) -> ApiResult<s::PayGateModeDto> {
    require_admin(&headers)?;
    with_shop(&state, move |store, _| Ok(mode_dto(store.paygate_mode()?))).await
}

async fn set_paygate(
    State(state): State<AppState>,
    headers: HeaderMap,
    payload: Result<Json<s::PayGateModeDto>, JsonRejection>,
) -> ApiResult<s::PayGateModeDto> {
    require_admin(&headers)?;
    let request = body(payload)?;
    with_shop(&state, move |store, _| {
        let mode = map::enum_in(request.mode.name(), PayGateMode::parse)?;
        store.set_paygate_mode(mode)?;
        Ok(mode_dto(mode))
    })
    .await
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

#[cfg(test)]
mod tests;
