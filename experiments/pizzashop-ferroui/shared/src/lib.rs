//! PizzaShop.Shared (contract SharedDtoBoundary): the JSON wire model between
//! the API and the client. Prices are integer cents.

use serde::{Deserialize, Serialize};

pub mod routes {
    pub const HEALTH: &str = "/health";
    pub const MENU: &str = "/api/menu";
    pub const PIZZA: &str = "/api/pizzas/{id}";
    pub const QUOTE: &str = "/api/quote";
    pub const ORDERS: &str = "/api/orders";
    pub const ORDER: &str = "/api/orders/{id}";
    pub const CANCEL_ORDER: &str = "/api/orders/{id}/cancel";
    pub const ADMIN_ORDERS: &str = "/api/admin/orders";
    pub const ADVANCE_ORDER: &str = "/api/admin/orders/{id}/advance";
    pub const VOLUME: &str = "/api/admin/analytics/volume";
    pub const REVENUE: &str = "/api/admin/analytics/revenue";
    pub const ADMIN_MENU: &str = "/api/admin/menu";
    pub const ADMIN_PIZZAS: &str = "/api/admin/menu/pizzas";
    pub const ADMIN_PIZZA: &str = "/api/admin/menu/pizzas/{id}";
    pub const DISABLE_PIZZA: &str = "/api/admin/menu/pizzas/{id}/disable";
    pub const PAYGATE: &str = "/api/admin/paygate";

    pub const ADMIN_HEADER: &str = "X-PizzaShop-Admin";
    pub const DEFAULT_BASE_URL: &str = "http://localhost:5100";

    pub fn with_id(route: &str, id: u32) -> String {
        route.replace("{id}", &id.to_string())
    }
}

macro_rules! wire_enum {
    ($name:ident { $($variant:ident: $label:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $name { $($variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn name(self) -> &'static str {
                match self { $($name::$variant => stringify!($variant)),+ }
            }

            pub fn label(self) -> &'static str {
                match self { $($name::$variant => $label),+ }
            }

            pub fn parse(text: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|value| value.name().eq_ignore_ascii_case(text))
            }
        }
    };
}

wire_enum!(OrderStatus {
    Pending: "Pending",
    Confirmed: "Confirmed",
    Preparing: "Preparing",
    Baking: "Baking",
    Ready: "Ready",
    OutForDelivery: "Out for delivery",
    Delivered: "Delivered",
    Cancelled: "Cancelled",
});

wire_enum!(PizzaSize {
    Small: "Small 10\"",
    Medium: "Medium 12\"",
    Large: "Large 14\"",
    ExtraLarge: "Extra large 18\"",
});

wire_enum!(CrustType {
    Thin: "Thin",
    Classic: "Classic",
    ThickCrust: "Thick",
    Stuffed: "Stuffed",
});

wire_enum!(ToppingCategory {
    Meat: "Meat",
    Vegetable: "Vegetable",
    Cheese: "Cheese",
    Sauce: "Sauce",
});

wire_enum!(PayGateMode {
    Stub: "Stub (payments succeed)",
    FaultInject: "Fault inject (card declined)",
});

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToppingDto {
    pub id: u32,
    pub name: String,
    pub price_cents: i64,
    pub category: ToppingCategory,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PizzaDto {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub base_price_cents: i64,
    pub size: PizzaSize,
    pub crust: CrustType,
    pub is_available: bool,
    pub is_specialty: bool,
    pub is_signature: bool,
    pub recipe_toppings: Vec<ToppingDto>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuDto {
    pub specialty: Vec<PizzaDto>,
    pub custom: Vec<PizzaDto>,
    pub toppings: Vec<ToppingDto>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemRequestDto {
    pub pizza_id: u32,
    pub size: PizzaSize,
    pub crust: CrustType,
    pub topping_ids: Vec<u32>,
    pub quantity: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteDto {
    pub item_price_cents: i64,
    pub line_total_cents: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddressDto {
    pub street: String,
    pub city: String,
    pub state: String,
    pub zip_code: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceOrderRequest {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub address: AddressDto,
    pub items: Vec<ItemRequestDto>,
    pub payment_method: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderItemDto {
    pub pizza_id: u32,
    pub pizza_name: String,
    pub size: PizzaSize,
    pub crust: CrustType,
    pub toppings: Vec<String>,
    pub quantity: u32,
    pub item_price_cents: i64,
    pub line_total_cents: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderDto {
    pub id: u32,
    pub customer_id: u32,
    pub status: OrderStatus,
    pub items: Vec<OrderItemDto>,
    pub total_cents: i64,
    pub address: AddressDto,
    pub created_at: String,
    pub completed_at: Option<String>,
    pub cancellation_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelOrderRequest {
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyCountDto {
    pub date: String,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevenueSliceDto {
    pub pizza_name: String,
    pub revenue_cents: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PizzaDraftDto {
    pub name: String,
    pub description: String,
    pub base_price_cents: i64,
    pub size: PizzaSize,
    pub crust: CrustType,
    pub is_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PayGateModeDto {
    pub mode: PayGateMode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorDto {
    pub error: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_dto_round_trips_with_camel_case_fields() {
        let order = OrderDto {
            id: 4,
            customer_id: 2,
            status: OrderStatus::OutForDelivery,
            items: vec![OrderItemDto {
                pizza_id: 1,
                pizza_name: "Margherita".into(),
                size: PizzaSize::ExtraLarge,
                crust: CrustType::ThickCrust,
                toppings: vec!["Basil".into()],
                quantity: 2,
                item_price_cents: 1999,
                line_total_cents: 3998,
            }],
            total_cents: 3998,
            address: AddressDto { street: "1 Main".into(), city: "X".into(), state: "IL".into(), zip_code: "62701".into() },
            created_at: "2026-12-01T12:00:00Z".into(),
            completed_at: None,
            cancellation_reason: None,
        };
        let json = serde_json::to_string(&order).unwrap();
        assert!(json.contains(r#""status":"OutForDelivery""#) && json.contains(r#""totalCents":3998"#), "{json}");
        assert_eq!(serde_json::from_str::<OrderDto>(&json).unwrap(), order);
    }

    #[test]
    fn route_ids_and_enum_parsing() {
        assert_eq!(routes::with_id(routes::CANCEL_ORDER, 12), "/api/orders/12/cancel");
        assert_eq!(PizzaSize::parse("extralarge"), Some(PizzaSize::ExtraLarge));
        assert_eq!(OrderStatus::parse("bogus"), None);
    }
}
