use crate::analytics::{revenue_by_pizza, volume_by_date, DateRange};
use crate::dates::{format_timestamp, parse_date};
use crate::model::*;
use crate::ports::*;
use crate::pricing::item_price;
use crate::service::*;
use crate::DomainError;
use std::cell::{Cell, RefCell};

#[derive(Default)]
struct Fakes {
    orders: RefCell<Vec<Order>>,
    pizzas: RefCell<Vec<Pizza>>,
    toppings: Vec<Topping>,
    customers: RefCell<Vec<String>>,
    decline: Cell<bool>,
    refund_fails: Cell<bool>,
    refunds: RefCell<Vec<String>>,
    events: RefCell<Vec<(u32, String)>>,
    now: RefCell<String>,
}

impl OrderRepository for Fakes {
    fn save(&self, order: &Order) -> Result<Order, DomainError> {
        let mut orders = self.orders.borrow_mut();
        let mut saved = order.clone();
        if saved.id == 0 {
            saved.id = orders.len() as u32 + 1;
            orders.push(saved.clone());
        } else {
            *orders.iter_mut().find(|o| o.id == saved.id).unwrap() = saved.clone();
        }
        Ok(saved)
    }
    fn get_by_id(&self, id: u32) -> Result<Option<Order>, DomainError> {
        Ok(self.orders.borrow().iter().find(|o| o.id == id).cloned())
    }
    fn list(&self, status: Option<OrderStatus>) -> Result<Vec<Order>, DomainError> {
        Ok(self.orders.borrow().iter().filter(|o| status.is_none_or(|s| o.status == s)).cloned().collect())
    }
}

impl MenuRepository for Fakes {
    fn pizzas(&self) -> Result<Vec<Pizza>, DomainError> {
        Ok(self.pizzas.borrow().clone())
    }
    fn toppings(&self) -> Result<Vec<Topping>, DomainError> {
        Ok(self.toppings.clone())
    }
    fn pizza(&self, id: u32) -> Result<Option<Pizza>, DomainError> {
        Ok(self.pizzas.borrow().iter().find(|p| p.id == id).cloned())
    }
    fn save_pizza(&self, pizza: &Pizza) -> Result<Pizza, DomainError> {
        let mut pizzas = self.pizzas.borrow_mut();
        let mut saved = pizza.clone();
        if saved.id == 0 {
            saved.id = pizzas.iter().map(|p| p.id).max().unwrap_or(0) + 1;
            pizzas.push(saved.clone());
        } else {
            *pizzas.iter_mut().find(|p| p.id == saved.id).unwrap() = saved.clone();
        }
        Ok(saved)
    }
}

impl CustomerRepository for Fakes {
    fn register(&self, email: &str, _: &str, _: Option<&str>, address: &Address) -> Result<(u32, Address), DomainError> {
        let mut customers = self.customers.borrow_mut();
        let id = match customers.iter().position(|e| e == email) {
            Some(at) => at + 1,
            None => {
                customers.push(email.to_owned());
                customers.len()
            }
        };
        Ok((id as u32, Address { id: 7, ..address.clone() }))
    }
}

impl PaymentGateway for Fakes {
    fn charge(&self, order_id: u32, _: Money, _: &str) -> Result<String, PaymentFailure> {
        if self.decline.get() { Err(PaymentFailure("card_declined".into())) } else { Ok(format!("pi_{order_id}")) }
    }
    fn refund(&self, reference: &str, _: Money) -> Result<(), PaymentFailure> {
        if self.refund_fails.get() {
            return Err(PaymentFailure("gateway unavailable".into()));
        }
        self.refunds.borrow_mut().push(reference.to_owned());
        Ok(())
    }
}

impl Notifier for Fakes {
    fn notify(&self, order: &Order, event: &str) -> Result<(), DomainError> {
        self.events.borrow_mut().push((order.id, event.to_owned()));
        Ok(())
    }
}

impl Clock for Fakes {
    fn now(&self) -> String {
        self.now.borrow().clone()
    }
}

fn topping(id: u32, name: &str, cents: i64, category: ToppingCategory) -> Topping {
    Topping { id, name: name.into(), price: Money(cents), category, is_available: true }
}

fn fakes() -> Fakes {
    let toppings = vec![
        topping(1, "Pepperoni", 150, ToppingCategory::Meat),
        topping(2, "Mushrooms", 100, ToppingCategory::Vegetable),
        topping(3, "Feta", 125, ToppingCategory::Cheese),
        topping(4, "Pesto", 75, ToppingCategory::Sauce),
    ];
    let pizza = |id, name: &str, cents, specialty| Pizza {
        id,
        name: name.into(),
        description: String::new(),
        base_price: Money(cents),
        size: PizzaSize::Medium,
        crust: CrustType::Classic,
        is_available: true,
        specialty,
    };
    let fakes = Fakes { toppings: toppings.clone(), now: RefCell::new("2026-12-01T12:00:00Z".into()), ..Default::default() };
    *fakes.pizzas.borrow_mut() = vec![
        pizza(1, "Build Your Own", 1000, None),
        pizza(
            2,
            "Garden Supreme",
            1500,
            Some(Specialty { recipe_toppings: vec![toppings[1].clone(), toppings[2].clone()], is_signature: false }),
        ),
    ];
    fakes
}

fn shop(f: &Fakes) -> Shop<'_> {
    Shop { orders: f, menu: f, customers: f, payments: f, notifier: f, clock: f }
}

fn item(pizza_id: u32, size: PizzaSize, topping_ids: &[u32], quantity: u32) -> ItemRequest {
    ItemRequest { pizza_id, size, crust: CrustType::Thin, topping_ids: topping_ids.to_vec(), quantity }
}

fn checkout(items: Vec<ItemRequest>) -> CheckoutRequest {
    CheckoutRequest {
        email: "ana@example.com".into(),
        name: "Ana".into(),
        phone: None,
        address: Address { id: 0, street: "1 Main St".into(), city: "Springfield".into(), state: "IL".into(), zip_code: "62701".into() },
        items,
        payment_method: "4242".into(),
    }
}

#[test]
fn quote_custom_pizza_adds_toppings_then_scales_by_size() {
    let f = fakes();
    // (10.00 + 1.50 + 1.00) * 1.25 = 15.625 -> 15.63
    let quoted = shop(&f).quote(&item(1, PizzaSize::Large, &[1, 2], 2)).unwrap();
    assert_eq!(quoted.item_price, Money(1563));
    assert_eq!(quoted.line_total(), Money(3126));
}

#[test]
fn item_price_size_factors_match_decision_spec() {
    let f = fakes();
    let pizza = &f.pizzas.borrow()[0];
    let prices: Vec<i64> = PizzaSize::ALL.iter().map(|s| item_price(pizza, &[], *s).0).collect();
    assert_eq!(prices, [800, 1000, 1250, 1600]);
}

#[test]
fn quote_specialty_uses_fixed_recipe_in_base_price() {
    let f = fakes();
    let s = shop(&f);
    let quoted = s.quote(&item(2, PizzaSize::Small, &[], 1)).unwrap();
    assert_eq!(quoted.item_price, Money(1200));
    assert_eq!(quoted.toppings.iter().map(|t| t.id).collect::<Vec<_>>(), [2, 3]);
    assert!(matches!(s.quote(&item(2, PizzaSize::Small, &[1], 1)), Err(DomainError::Validation(_))));
}

#[test]
fn quote_rejects_bad_quantity_duplicate_or_unknown_toppings_and_disabled_pizza() {
    let f = fakes();
    let s = shop(&f);
    assert!(matches!(s.quote(&item(1, PizzaSize::Medium, &[], 0)), Err(DomainError::Validation(_))));
    assert!(matches!(s.quote(&item(1, PizzaSize::Medium, &[], 21)), Err(DomainError::Validation(_))));
    assert!(matches!(s.quote(&item(1, PizzaSize::Medium, &[1, 1], 1)), Err(DomainError::Validation(_))));
    assert!(matches!(s.quote(&item(1, PizzaSize::Medium, &[99], 1)), Err(DomainError::Validation(_))));
    s.disable_pizza(1).unwrap();
    assert!(matches!(s.quote(&item(1, PizzaSize::Medium, &[], 1)), Err(DomainError::NotFound(_))));
}

#[test]
fn place_order_approved_payment_confirms_and_totals_lines() {
    let f = fakes();
    let order = shop(&f).place_order(&checkout(vec![item(1, PizzaSize::Medium, &[1], 2), item(2, PizzaSize::Medium, &[], 1)])).unwrap();
    assert_eq!(order.id, 1);
    assert_eq!(order.status, OrderStatus::Confirmed);
    assert_eq!(order.total_price, Money(1150 * 2 + 1500));
    assert_eq!(order.payment_reference.as_deref(), Some("pi_1"));
    assert_eq!(order.delivery_address.id, 7);
    assert_eq!(*f.events.borrow(), [(1, "Confirmed".to_string())]);
}

#[test]
fn place_order_declined_payment_cancels_with_gateway_reason() {
    let f = fakes();
    f.decline.set(true);
    let order = shop(&f).place_order(&checkout(vec![item(1, PizzaSize::Medium, &[], 1)])).unwrap();
    assert_eq!(order.status, OrderStatus::Cancelled);
    assert_eq!(order.cancellation_reason.as_deref(), Some("Payment failed: card_declined"));
    assert!(order.validate().is_ok());
}

#[test]
fn place_order_validates_customer_address_cart_and_payment_before_saving() {
    let f = fakes();
    let s = shop(&f);
    let mut bad = checkout(vec![item(1, PizzaSize::Medium, &[], 1)]);
    bad.email = "not-an-email".into();
    assert!(s.place_order(&bad).is_err());
    let mut bad = checkout(vec![item(1, PizzaSize::Medium, &[], 1)]);
    bad.address.zip_code = "6270".into();
    assert!(s.place_order(&bad).is_err());
    assert!(s.place_order(&checkout(vec![])).is_err());
    let mut bad = checkout(vec![item(1, PizzaSize::Medium, &[], 1)]);
    bad.payment_method = " ".into();
    assert!(s.place_order(&bad).is_err());
    assert!(f.orders.borrow().is_empty());
}

#[test]
fn advance_order_walks_lifecycle_and_stamps_delivery() {
    let f = fakes();
    let s = shop(&f);
    let id = s.place_order(&checkout(vec![item(1, PizzaSize::Medium, &[], 1)])).unwrap().id;
    *f.now.borrow_mut() = "2026-12-01T13:00:00Z".into();
    let mut seen = Vec::new();
    while let Ok(order) = s.advance_order(id) {
        seen.push(order.status);
    }
    assert_eq!(seen, &OrderStatus::SEQUENCE[2..]);
    let delivered = s.order(id).unwrap();
    assert_eq!(delivered.completed_at.as_deref(), Some("2026-12-01T13:00:00Z"));
    assert!(matches!(s.advance_order(id), Err(DomainError::InvalidTransition(_))));
    assert!(matches!(s.cancel_order(id, "late"), Err(DomainError::InvalidTransition(_))));
}

#[test]
fn advance_order_does_not_confirm_pending_or_revive_cancelled() {
    let f = fakes();
    let s = shop(&f);
    let pending = f
        .save(&Order {
            id: 0,
            customer_id: 1,
            items: vec![s.quote(&item(1, PizzaSize::Medium, &[], 1)).unwrap()],
            status: OrderStatus::Pending,
            total_price: Money(1000),
            delivery_address: checkout(vec![]).address,
            created_at: "2026-12-01T12:00:00Z".into(),
            completed_at: None,
            cancellation_reason: None,
            payment_reference: None,
        })
        .unwrap();
    assert!(matches!(s.advance_order(pending.id), Err(DomainError::InvalidTransition(_))));
    s.cancel_order(pending.id, "Changed my mind").unwrap();
    assert!(matches!(s.advance_order(pending.id), Err(DomainError::InvalidTransition(_))));
    assert!(f.refunds.borrow().is_empty(), "an unpaid order is not refunded");
}

#[test]
fn cancel_confirmed_order_refunds_and_failed_refund_keeps_order() {
    let f = fakes();
    let s = shop(&f);
    let id = s.place_order(&checkout(vec![item(1, PizzaSize::Medium, &[], 1)])).unwrap().id;
    f.refund_fails.set(true);
    assert!(matches!(s.cancel_order(id, "Too slow"), Err(DomainError::Payment(_))));
    assert_eq!(s.order(id).unwrap().status, OrderStatus::Confirmed);
    f.refund_fails.set(false);
    assert!(matches!(s.cancel_order(id, "  "), Err(DomainError::Validation(_))));
    let cancelled = s.cancel_order(id, "Too slow").unwrap();
    assert_eq!(cancelled.status, OrderStatus::Cancelled);
    assert_eq!(*f.refunds.borrow(), ["pi_1"]);
    s.advance_order(id).unwrap_err();
    assert!(matches!(s.cancel_order(id, "again"), Err(DomainError::InvalidTransition(_))));
}

#[test]
fn browse_menu_hides_disabled_and_filters_by_category() {
    let f = fakes();
    let s = shop(&f);
    let all = s.browse_menu(&MenuFilter::default()).unwrap();
    assert_eq!((all.specialty.len(), all.custom.len(), all.toppings.len()), (1, 1, 4));
    let meat = s.browse_menu(&MenuFilter { category: Some(ToppingCategory::Meat), ..Default::default() }).unwrap();
    assert!(meat.specialty.is_empty(), "Garden Supreme has no meat");
    assert_eq!(meat.toppings.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["Pepperoni"]);
    let thin = s.browse_menu(&MenuFilter { crust: Some(CrustType::Thin), ..Default::default() }).unwrap();
    assert!(thin.custom.is_empty() && thin.specialty.is_empty());
    s.disable_pizza(2).unwrap();
    assert!(s.browse_menu(&MenuFilter::default()).unwrap().specialty.is_empty());
    assert_eq!(s.all_pizzas().unwrap().len(), 2, "disabling keeps the record");
}

#[test]
fn manage_menu_validates_price_range_and_keeps_recipe_on_update() {
    let f = fakes();
    let s = shop(&f);
    let draft = |cents| PizzaDraft {
        name: "Margherita".into(),
        description: "Basil".into(),
        base_price: Money(cents),
        size: PizzaSize::Large,
        crust: CrustType::Thin,
        is_available: true,
    };
    assert!(s.add_pizza(&draft(598)).is_err());
    assert!(s.add_pizza(&draft(5000)).is_err());
    assert_eq!(s.add_pizza(&draft(1299)).unwrap().id, 3);
    let updated = s.update_pizza(2, &draft(1700)).unwrap();
    assert_eq!(updated.specialty.unwrap().recipe_toppings.len(), 2);
}

#[test]
fn specialty_and_order_invariants_from_spec() {
    let f = fakes();
    let mut garden = f.pizzas.borrow()[1].clone();
    garden.specialty.as_mut().unwrap().is_signature = true;
    assert!(garden.validate().is_err(), "signature requires four");
    garden.specialty.as_mut().unwrap().recipe_toppings.truncate(1);
    garden.specialty.as_mut().unwrap().is_signature = false;
    assert!(garden.validate().is_err(), "has recipe");
    let s = shop(&f);
    let mut order = s.place_order(&checkout(vec![item(1, PizzaSize::Medium, &[], 1)])).unwrap();
    order.status = OrderStatus::Delivered;
    assert!(order.validate().is_err(), "delivered has timestamp");
}

#[test]
fn email_and_zip_patterns() {
    for ok in ["a@b.co", "first.last-1@mail.example.org"] {
        assert!(is_email(ok), "{ok}");
    }
    for bad in ["", "a@b", "@b.co", "a@@b.co", "a b@c.co", "a@b."] {
        assert!(!is_email(bad), "{bad}");
    }
    assert!(is_zip("62701") && is_zip("62701-1234"));
    assert!(!is_zip("6270") && !is_zip("62701-12") && !is_zip("abcde"));
}

#[test]
fn analytics_zero_fill_days_and_exclude_cancelled() {
    let f = fakes();
    let s = shop(&f);
    *f.now.borrow_mut() = "2026-12-01T09:00:00Z".into();
    s.place_order(&checkout(vec![item(1, PizzaSize::Medium, &[], 2)])).unwrap();
    *f.now.borrow_mut() = "2026-12-03T09:00:00Z".into();
    s.place_order(&checkout(vec![item(2, PizzaSize::Medium, &[], 1)])).unwrap();
    f.decline.set(true);
    s.place_order(&checkout(vec![item(2, PizzaSize::Medium, &[], 5)])).unwrap();

    let orders = s.list_orders(None).unwrap();
    let range = DateRange::parse("2026-11-30", "2026-12-03").unwrap();
    let volume: Vec<u32> = volume_by_date(&orders, &range).into_iter().map(|(_, n)| n).collect();
    assert_eq!(volume, [0, 1, 0, 1]);
    assert_eq!(
        revenue_by_pizza(&orders, &range),
        [("Build Your Own".to_string(), Money(2000)), ("Garden Supreme".to_string(), Money(1500))]
    );
    assert!(DateRange::parse("2026-12-03", "2026-12-01").is_err());
    assert!(DateRange::parse("2025-01-01", "2026-12-31").is_err());
}

#[test]
fn dates_round_trip_and_reject_impossible_days() {
    assert_eq!(format_timestamp(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_timestamp(1_798_761_600), "2027-01-01T00:00:00Z");
    assert_eq!(parse_date("2024-02-29"), Some(19_782));
    assert_eq!(parse_date("2026-02-29"), None);
    assert_eq!(parse_date("2026-13-01"), None);
}
