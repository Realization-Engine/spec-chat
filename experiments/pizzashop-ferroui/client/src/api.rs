//! A blocking HTTP client for the routes of the shared crate. Calls run on
//! the UI thread; the API is local, so each one is short.

use pizzashop_shared::{self as s, routes};
use serde::de::DeserializeOwned;
use serde::Serialize;
use ureq::Agent;

pub const API_ENV: &str = "PIZZASHOP_API";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiClient {
    base: String,
    admin: bool,
}

pub type ApiResult<T> = Result<T, String>;

impl ApiClient {
    pub fn new(base: impl Into<String>, admin: bool) -> ApiClient {
        ApiClient { base: base.into().trim_end_matches('/').to_owned(), admin }
    }

    pub fn from_env(admin: bool) -> ApiClient {
        ApiClient::new(std::env::var(API_ENV).unwrap_or_else(|_| routes::DEFAULT_BASE_URL.into()), admin)
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn agent() -> Agent {
        Agent::config_builder().http_status_as_error(false).build().into()
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }

    fn finish<T: DeserializeOwned>(&self, result: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> ApiResult<T> {
        let mut response = result.map_err(|error| format!("Cannot reach the PizzaShop API at {}: {error}", self.base))?;
        let status = response.status();
        if status.is_success() {
            return response.body_mut().read_json::<T>().map_err(|error| format!("Unexpected response: {error}"));
        }
        let error = response.body_mut().read_json::<s::ErrorDto>().map(|e| e.error);
        Err(error.unwrap_or_else(|_| format!("The API answered {status}.")))
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> ApiResult<T> {
        let request = Self::agent().get(self.url(path));
        let request = if self.admin { request.header(routes::ADMIN_HEADER, "true") } else { request };
        self.finish(request.call())
    }

    fn send<B: Serialize, T: DeserializeOwned>(&self, method: &str, path: &str, body: Option<&B>) -> ApiResult<T> {
        let agent = Self::agent();
        let url = self.url(path);
        let request = match method {
            "PUT" => agent.put(url),
            _ => agent.post(url),
        };
        let request = if self.admin { request.header(routes::ADMIN_HEADER, "true") } else { request };
        let result = match body {
            Some(body) => request.send_json(body),
            None => request.send_empty(),
        };
        self.finish(result)
    }

    pub fn menu(&self, size: Option<s::PizzaSize>, crust: Option<s::CrustType>, category: Option<s::ToppingCategory>) -> ApiResult<s::MenuDto> {
        let query: Vec<String> = [("size", size.map(s::PizzaSize::name)), ("crust", crust.map(s::CrustType::name)), ("category", category.map(s::ToppingCategory::name))]
            .into_iter()
            .filter_map(|(key, value)| value.map(|value| format!("{key}={value}")))
            .collect();
        let path = if query.is_empty() { routes::MENU.to_owned() } else { format!("{}?{}", routes::MENU, query.join("&")) };
        self.get(&path)
    }

    pub fn pizza(&self, id: u32) -> ApiResult<s::PizzaDto> {
        self.get(&routes::with_id(routes::PIZZA, id))
    }

    pub fn quote(&self, item: &s::ItemRequestDto) -> ApiResult<s::QuoteDto> {
        self.send("POST", routes::QUOTE, Some(item))
    }

    pub fn place_order(&self, request: &s::PlaceOrderRequest) -> ApiResult<s::OrderDto> {
        self.send("POST", routes::ORDERS, Some(request))
    }

    pub fn order(&self, id: u32) -> ApiResult<s::OrderDto> {
        self.get(&routes::with_id(routes::ORDER, id))
    }

    pub fn cancel_order(&self, id: u32, reason: &str) -> ApiResult<s::OrderDto> {
        self.send("POST", &routes::with_id(routes::CANCEL_ORDER, id), Some(&s::CancelOrderRequest { reason: reason.into() }))
    }

    pub fn admin_orders(&self, status: Option<s::OrderStatus>) -> ApiResult<Vec<s::OrderDto>> {
        match status {
            Some(status) => self.get(&format!("{}?status={}", routes::ADMIN_ORDERS, status.name())),
            None => self.get(routes::ADMIN_ORDERS),
        }
    }

    pub fn advance_order(&self, id: u32) -> ApiResult<s::OrderDto> {
        self.send::<(), _>("POST", &routes::with_id(routes::ADVANCE_ORDER, id), None)
    }

    pub fn volume(&self, from: &str, to: &str) -> ApiResult<Vec<s::DailyCountDto>> {
        self.get(&format!("{}?from={from}&to={to}", routes::VOLUME))
    }

    pub fn revenue(&self, from: &str, to: &str) -> ApiResult<Vec<s::RevenueSliceDto>> {
        self.get(&format!("{}?from={from}&to={to}", routes::REVENUE))
    }

    pub fn paygate(&self) -> ApiResult<s::PayGateMode> {
        self.get::<s::PayGateModeDto>(routes::PAYGATE).map(|dto| dto.mode)
    }

    pub fn set_paygate(&self, mode: s::PayGateMode) -> ApiResult<s::PayGateMode> {
        self.send::<_, s::PayGateModeDto>("PUT", routes::PAYGATE, Some(&s::PayGateModeDto { mode })).map(|dto| dto.mode)
    }
}
