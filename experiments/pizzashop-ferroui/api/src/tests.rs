//! Integration tests: each request goes through the router to a fresh SQLite
//! file, as in production.

use crate::app;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use pizzashop_shared::{self as s, routes};
use serde_json::{json, Value};
use std::path::PathBuf;
use tower::ServiceExt;

struct TestDb(PathBuf);

impl TestDb {
    fn new(name: &str) -> TestDb {
        let path = std::env::temp_dir().join(format!("pizzashop-api-{name}-{}.db", std::process::id()));
        let db = TestDb(path);
        db.clean();
        pizzashop_infrastructure::Store::create(&db.0).unwrap();
        db
    }

    fn clean(&self) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", self.0.display()));
        }
    }

    async fn call(&self, method: &str, uri: &str, admin: bool, body: Option<Value>) -> (StatusCode, Value) {
        let mut request = Request::builder().method(method).uri(uri);
        if admin {
            request = request.header(routes::ADMIN_HEADER, "true");
        }
        let request = match body {
            Some(body) => request.header("content-type", "application/json").body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        }
        .unwrap();
        let response = app(self.0.clone()).oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }
}

impl Drop for TestDb {
    fn drop(&mut self) {
        self.clean();
    }
}

fn checkout(items: Value) -> Value {
    json!({
        "name": "Ann", "email": "ann@example.com", "phone": null,
        "address": { "street": "12 Elm St", "city": "Springfield", "state": "IL", "zipCode": "62701" },
        "items": items, "paymentMethod": "tok_visa"
    })
}

fn custom_item() -> Value {
    json!({ "pizzaId": 1, "size": "Large", "crust": "Classic", "toppingIds": [1, 5], "quantity": 2 })
}

#[tokio::test]
async fn menu_lists_specialty_first_and_filters() {
    let db = TestDb::new("menu");
    let (status, menu) = db.call("GET", routes::MENU, false, None).await;
    assert_eq!(status, StatusCode::OK);
    let menu: s::MenuDto = serde_json::from_value(menu).unwrap();
    assert_eq!((menu.specialty.len(), menu.custom.len(), menu.toppings.len()), (5, 2, 12));

    let (_, filtered) = db.call("GET", "/api/menu?category=Sauce", false, None).await;
    let filtered: s::MenuDto = serde_json::from_value(filtered).unwrap();
    assert_eq!(filtered.specialty.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["BBQ Chicken"]);
    assert!(filtered.toppings.iter().all(|t| t.category == s::ToppingCategory::Sauce));

    let (status, error) = db.call("GET", "/api/menu?size=Huge", false, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(error["error"].as_str().unwrap().contains("Huge"));
}

#[tokio::test]
async fn quote_matches_the_placed_order() {
    let db = TestDb::new("quote");
    let (status, quote) = db.call("POST", routes::QUOTE, false, Some(custom_item())).await;
    assert_eq!(status, StatusCode::OK);
    // (1099 + 199 + 99) * 1.25 = 1746.25, rounded half-up to 1746.
    assert_eq!(quote, json!({ "itemPriceCents": 1746, "lineTotalCents": 3492 }));

    let (status, order) = db.call("POST", routes::ORDERS, false, Some(checkout(json!([custom_item()])))).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(order["status"], "Confirmed");
    assert_eq!(order["totalCents"], 3492);

    let id = order["id"].as_u64().unwrap() as u32;
    let (status, fetched) = db.call("GET", &routes::with_id(routes::ORDER, id), false, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched, order);
}

#[tokio::test]
async fn admin_routes_require_the_header() {
    let db = TestDb::new("admin");
    let (status, error) = db.call("GET", routes::ADMIN_ORDERS, false, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(error["error"], "Admin mode is required.");
    let (status, _) = db.call("GET", routes::ADMIN_ORDERS, true, None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn lifecycle_advances_and_rejects_invalid_transitions() {
    let db = TestDb::new("lifecycle");
    let (_, order) = db.call("POST", routes::ORDERS, false, Some(checkout(json!([custom_item()])))).await;
    let id = order["id"].as_u64().unwrap() as u32;
    let advance = routes::with_id(routes::ADVANCE_ORDER, id);
    for expected in ["Preparing", "Baking", "Ready", "OutForDelivery", "Delivered"] {
        let (status, order) = db.call("POST", &advance, true, None).await;
        assert_eq!((status, order["status"].as_str().unwrap()), (StatusCode::OK, expected));
    }
    let (status, _) = db.call("POST", &advance, true, None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = db.call("POST", &routes::with_id(routes::CANCEL_ORDER, id), false, Some(json!({ "reason": "late" }))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = db.call("POST", &routes::with_id(routes::ADVANCE_ORDER, 999), true, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn fault_inject_cancels_the_order_with_the_gateway_reason() {
    let db = TestDb::new("paygate");
    let (status, _) = db.call("PUT", routes::PAYGATE, true, Some(json!({ "mode": "FaultInject" }))).await;
    assert_eq!(status, StatusCode::OK);
    let (_, order) = db.call("POST", routes::ORDERS, false, Some(checkout(json!([custom_item()])))).await;
    assert_eq!(order["status"], "Cancelled");
    assert_eq!(order["cancellationReason"], "Payment failed: card_declined");
    let (_, mode) = db.call("GET", routes::PAYGATE, true, None).await;
    assert_eq!(mode, json!({ "mode": "FaultInject" }));
}

#[tokio::test]
async fn analytics_exclude_cancelled_orders() {
    let db = TestDb::new("analytics");
    db.call("POST", routes::ORDERS, false, Some(checkout(json!([custom_item()])))).await;
    let (_, cancelled) = db.call("POST", routes::ORDERS, false, Some(checkout(json!([custom_item()])))).await;
    let id = cancelled["id"].as_u64().unwrap() as u32;
    db.call("POST", &routes::with_id(routes::CANCEL_ORDER, id), false, Some(json!({ "reason": "Changed mind" }))).await;

    let today = &cancelled["createdAt"].as_str().unwrap()[..10];
    let (status, volume) = db.call("GET", &format!("{}?from={today}&to={today}", routes::VOLUME), true, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(volume, json!([{ "date": today, "count": 1 }]));
    let (_, revenue) = db.call("GET", &format!("{}?from={today}&to={today}", routes::REVENUE), true, None).await;
    assert_eq!(revenue, json!([{ "pizzaName": "Build Your Own", "revenueCents": 3492 }]));

    let (status, _) = db.call("GET", routes::VOLUME, true, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn menu_management_and_bad_bodies() {
    let db = TestDb::new("manage");
    let draft = json!({ "name": "Hawaiian", "description": "Ham and pineapple", "basePriceCents": 1399,
                        "size": "Medium", "crust": "Classic", "isAvailable": true });
    let (status, pizza) = db.call("POST", routes::ADMIN_PIZZAS, true, Some(draft)).await;
    assert_eq!(status, StatusCode::CREATED);
    let id = pizza["id"].as_u64().unwrap() as u32;

    let (status, disabled) = db.call("POST", &routes::with_id(routes::DISABLE_PIZZA, id), true, None).await;
    assert_eq!((status, disabled["isAvailable"].as_bool()), (StatusCode::OK, Some(false)));
    let (status, _) = db.call("GET", &routes::with_id(routes::PIZZA, id), false, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, all) = db.call("GET", routes::ADMIN_MENU, true, None).await;
    assert_eq!(all.as_array().unwrap().len(), 8);

    let cheap = json!({ "name": "Cheap", "description": "", "basePriceCents": 100,
                        "size": "Small", "crust": "Thin", "isAvailable": true });
    let (status, _) = db.call("PUT", &routes::with_id(routes::ADMIN_PIZZA, id), true, Some(cheap)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, error) = db.call("POST", routes::QUOTE, false, Some(json!({ "pizzaId": "x" }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(error["error"].is_string());
}
