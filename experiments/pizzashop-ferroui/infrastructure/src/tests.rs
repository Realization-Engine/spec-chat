//! Conformance tests for the OrderRepository guarantees against SQLite, plus
//! the PayGate, outbox, and seed behavior the API relies on.

use crate::*;
use pizzashop_domain::ports::*;
use pizzashop_domain::*;

fn address() -> Address {
    Address { id: 0, street: "12 Elm St".into(), city: "Springfield".into(), state: "IL".into(), zip_code: "62701".into() }
}

fn pending_order(store: &Store, quantity: u32) -> Order {
    let (customer_id, delivery_address) = store.register("ann@example.com", "Ann", None, &address()).unwrap();
    let margherita = store.pizza(3).unwrap().unwrap();
    Order {
        id: 0,
        customer_id,
        items: vec![OrderItem {
            id: 0,
            pizza_id: margherita.id,
            pizza_name: margherita.name.clone(),
            size: PizzaSize::Large,
            crust: CrustType::Thin,
            toppings: margherita.specialty.unwrap().recipe_toppings,
            quantity,
            item_price: Money(1624),
        }],
        status: OrderStatus::Pending,
        total_price: Money(1624 * i64::from(quantity.max(1))),
        delivery_address,
        created_at: "2026-12-01T12:00:00Z".into(),
        completed_at: None,
        cancellation_reason: None,
        payment_reference: None,
    }
}

fn shop<'a>(store: &'a Store, payments: &'a PayGate<'a>, notifier: &'a Outbox<'a>) -> Shop<'a> {
    Shop { orders: store, menu: store, customers: store, payments, notifier, clock: &SystemClock }
}

fn temp_db(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("pizzashop-{name}-{}.db", std::process::id()));
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    path
}

#[test]
fn saves_and_reloads_the_whole_aggregate() {
    let store = Store::in_memory().unwrap();
    let saved = store.save(&pending_order(&store, 2)).unwrap();
    assert!(saved.id > 0);
    let loaded = store.get_by_id(saved.id).unwrap().unwrap();
    assert_eq!(loaded, saved);
    assert_eq!(loaded.items[0].toppings.len(), 3);
    assert_eq!(loaded.items[0].line_total(), Money(3248));
}

#[test]
fn assigns_unique_ids_and_unknown_ids_are_absent() {
    let store = Store::in_memory().unwrap();
    let first = store.save(&pending_order(&store, 1)).unwrap();
    let second = store.save(&pending_order(&store, 1)).unwrap();
    assert_ne!(first.id, second.id);
    assert_eq!(store.get_by_id(9999).unwrap(), None);
    assert_eq!(store.list(None).unwrap().len(), 2);
}

#[test]
fn failed_save_leaves_nothing_behind() {
    let store = Store::in_memory().unwrap();
    // Quantity 0 passes the order insert and fails the item CHECK constraint.
    let error = store.save(&pending_order(&store, 0)).unwrap_err();
    assert!(matches!(error, DomainError::Storage(_)), "{error:?}");
    assert!(store.list(None).unwrap().is_empty());

    let saved = store.save(&pending_order(&store, 1)).unwrap();
    let mut broken = saved.clone();
    broken.status = OrderStatus::Confirmed;
    broken.items[0].quantity = 0;
    assert!(store.save(&broken).is_err());
    assert_eq!(store.get_by_id(saved.id).unwrap().unwrap(), saved);
}

#[test]
fn updating_an_unknown_order_is_not_found() {
    let store = Store::in_memory().unwrap();
    let mut order = pending_order(&store, 1);
    order.id = 42;
    assert!(matches!(store.save(&order), Err(DomainError::NotFound(_))));
}

#[test]
fn orders_survive_reopening_the_database() {
    let path = temp_db("restart");
    let id = {
        let store = Store::create(&path).unwrap();
        store.save(&pending_order(&store, 1)).unwrap().id
    };
    let reopened = Store::create(&path).unwrap();
    assert_eq!(reopened.get_by_id(id).unwrap().unwrap().items.len(), 1);
    assert_eq!(reopened.pizzas().unwrap().len(), 7, "seed runs once");
    drop(reopened);
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

#[test]
fn seed_menu_satisfies_domain_invariants() {
    let store = Store::in_memory().unwrap();
    for pizza in store.pizzas().unwrap() {
        pizza.validate().unwrap();
    }
    for topping in store.toppings().unwrap() {
        topping.validate().unwrap();
    }
}

#[test]
fn place_order_through_sqlite_confirms_and_records_notification() {
    let store = Store::in_memory().unwrap();
    let (payments, notifier) = (PayGate(&store), Outbox(&store));
    let shop = shop(&store, &payments, &notifier);
    let order = shop
        .place_order(&CheckoutRequest {
            email: "ann@example.com".into(),
            name: "Ann".into(),
            phone: None,
            address: address(),
            items: vec![ItemRequest { pizza_id: 1, size: PizzaSize::Medium, crust: CrustType::Classic, topping_ids: vec![1, 5], quantity: 1 }],
            payment_method: "tok_visa".into(),
        })
        .unwrap();
    assert_eq!(order.status, OrderStatus::Confirmed);
    assert_eq!(order.total_price, Money(1099 + 199 + 99));
    assert_eq!(store.notifications().unwrap(), vec![(order.id, "ann@example.com".into(), "Confirmed".into())]);
}

#[test]
fn fault_inject_declines_payment_and_refund() {
    let store = Store::in_memory().unwrap();
    let (payments, notifier) = (PayGate(&store), Outbox(&store));
    let shop = shop(&store, &payments, &notifier);
    let request = CheckoutRequest {
        email: "bo@example.com".into(),
        name: "Bo".into(),
        phone: Some("555-0100".into()),
        address: address(),
        items: vec![ItemRequest { pizza_id: 5, size: PizzaSize::Large, crust: CrustType::Classic, topping_ids: vec![], quantity: 1 }],
        payment_method: "tok_visa".into(),
    };
    let paid = shop.place_order(&request).unwrap();
    store.set_paygate_mode(PayGateMode::FaultInject).unwrap();
    assert_eq!(store.paygate_mode().unwrap(), PayGateMode::FaultInject);

    let declined = shop.place_order(&request).unwrap();
    assert_eq!(declined.status, OrderStatus::Cancelled);
    assert_eq!(declined.cancellation_reason.as_deref(), Some("Payment failed: card_declined"));

    assert!(matches!(shop.cancel_order(paid.id, "Changed mind"), Err(DomainError::Payment(_))));
    assert_eq!(store.get_by_id(paid.id).unwrap().unwrap().status, OrderStatus::Confirmed);
}

#[test]
fn disabled_pizza_is_kept_and_customers_are_reused() {
    let store = Store::in_memory().unwrap();
    let mut pizza = store.pizza(4).unwrap().unwrap();
    pizza.is_available = false;
    let saved = store.save_pizza(&pizza).unwrap();
    assert!(!saved.is_available);
    assert_eq!(saved.specialty.unwrap().recipe_toppings.len(), 2);

    let (first, a) = store.register("ANN@example.com", "Ann", None, &address()).unwrap();
    let (second, b) = store.register("ann@example.com", "Ann B", None, &address()).unwrap();
    assert_eq!((first, a.id), (second, b.id));
}
