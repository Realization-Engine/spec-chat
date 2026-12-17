use pizzashop_domain::dates::format_timestamp;
use pizzashop_domain::ports::*;
use pizzashop_domain::*;
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// One SQLite connection. The API opens one per request, so no state lives
/// in the process between requests (constraint ApiStateless).
pub struct Store {
    conn: Connection,
}

fn storage(error: rusqlite::Error) -> DomainError {
    DomainError::Storage(format!("Storage error: {error}"))
}

fn parse<T>(text: &str, parse: fn(&str) -> Option<T>) -> rusqlite::Result<T> {
    parse(text).ok_or_else(|| rusqlite::Error::InvalidColumnName(format!("unknown value {text}")))
}

const PAYGATE_KEY: &str = "paygate_mode";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PayGateMode {
    Stub,
    FaultInject,
}

impl PayGateMode {
    pub fn name(self) -> &'static str {
        match self {
            PayGateMode::Stub => "Stub",
            PayGateMode::FaultInject => "FaultInject",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [PayGateMode::Stub, PayGateMode::FaultInject].into_iter().find(|m| m.name().eq_ignore_ascii_case(text))
    }
}

impl Store {
    /// Opens the database, creating the schema and seed menu when missing.
    pub fn create(path: impl AsRef<Path>) -> Result<Store, DomainError> {
        let store = Store::open(path)?;
        store.initialize()?;
        Ok(store)
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Store, DomainError> {
        let conn = Connection::open(path).map_err(storage)?;
        conn.busy_timeout(Duration::from_secs(5)).map_err(storage)?;
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;").map_err(storage)?;
        Ok(Store { conn })
    }

    pub fn in_memory() -> Result<Store, DomainError> {
        let conn = Connection::open_in_memory().map_err(storage)?;
        conn.execute_batch("PRAGMA foreign_keys = ON;").map_err(storage)?;
        let store = Store { conn };
        store.initialize()?;
        Ok(store)
    }

    fn initialize(&self) -> Result<(), DomainError> {
        let tx = self.conn.unchecked_transaction().map_err(storage)?;
        tx.execute_batch(crate::schema::SCHEMA).map_err(storage)?;
        crate::seed::seed(&tx).map_err(storage)?;
        tx.commit().map_err(storage)
    }

    pub fn paygate_mode(&self) -> Result<PayGateMode, DomainError> {
        let value: Option<String> = self
            .conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [PAYGATE_KEY], |row| row.get(0))
            .optional()
            .map_err(storage)?;
        Ok(value.as_deref().and_then(PayGateMode::parse).unwrap_or(PayGateMode::Stub))
    }

    pub fn set_paygate_mode(&self, mode: PayGateMode) -> Result<(), DomainError> {
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![PAYGATE_KEY, mode.name()],
            )
            .map(|_| ())
            .map_err(storage)
    }

    /// Outbox rows as (order ID, recipient, event), oldest first.
    pub fn notifications(&self) -> Result<Vec<(u32, String, String)>, DomainError> {
        let mut statement =
            self.conn.prepare("SELECT order_id, email, event FROM notifications ORDER BY id").map_err(storage)?;
        let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).map_err(storage)?;
        rows.collect::<Result<_, _>>().map_err(storage)
    }

    fn toppings_where(&self, clause: &str, id: Option<u32>) -> rusqlite::Result<Vec<Topping>> {
        let sql = format!("SELECT id, name, price_cents, category, is_available FROM toppings {clause} ORDER BY id");
        let mut statement = self.conn.prepare(&sql)?;
        let map = |row: &Row| -> rusqlite::Result<Topping> {
            Ok(Topping {
                id: row.get(0)?,
                name: row.get(1)?,
                price: Money(row.get(2)?),
                category: parse(&row.get::<_, String>(3)?, ToppingCategory::parse)?,
                is_available: row.get(4)?,
            })
        };
        let rows = match id {
            Some(id) => statement.query_map([id], map)?.collect(),
            None => statement.query_map([], map)?.collect(),
        };
        rows
    }

    fn recipe(&self, pizza_id: u32) -> rusqlite::Result<Vec<Topping>> {
        let mut statement = self.conn.prepare(
            "SELECT t.id, t.name, t.price_cents, t.category, t.is_available FROM pizza_recipe r
             JOIN toppings t ON t.id = r.topping_id WHERE r.pizza_id = ?1 ORDER BY r.position",
        )?;
        let rows = statement.query_map([pizza_id], |row| {
            Ok(Topping {
                id: row.get(0)?,
                name: row.get(1)?,
                price: Money(row.get(2)?),
                category: parse(&row.get::<_, String>(3)?, ToppingCategory::parse)?,
                is_available: row.get(4)?,
            })
        })?;
        rows.collect()
    }

    fn pizzas_where(&self, clause: &str, id: Option<u32>) -> rusqlite::Result<Vec<Pizza>> {
        let sql = format!(
            "SELECT id, name, description, base_price_cents, size, crust, is_available, is_specialty, is_signature
             FROM pizzas {clause} ORDER BY id"
        );
        let mut statement = self.conn.prepare(&sql)?;
        let map = |row: &Row| -> rusqlite::Result<(Pizza, bool, bool)> {
            Ok((
                Pizza {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    base_price: Money(row.get(3)?),
                    size: parse(&row.get::<_, String>(4)?, PizzaSize::parse)?,
                    crust: parse(&row.get::<_, String>(5)?, CrustType::parse)?,
                    is_available: row.get(6)?,
                    specialty: None,
                },
                row.get(7)?,
                row.get(8)?,
            ))
        };
        let rows: Vec<(Pizza, bool, bool)> = match id {
            Some(id) => statement.query_map([id], map)?.collect::<Result<_, _>>()?,
            None => statement.query_map([], map)?.collect::<Result<_, _>>()?,
        };
        rows.into_iter()
            .map(|(mut pizza, is_specialty, is_signature)| {
                if is_specialty {
                    pizza.specialty = Some(Specialty { recipe_toppings: self.recipe(pizza.id)?, is_signature });
                }
                Ok(pizza)
            })
            .collect()
    }

    fn load_order(&self, row: &Row) -> rusqlite::Result<Order> {
        let id: u32 = row.get(0)?;
        Ok(Order {
            id,
            customer_id: row.get(1)?,
            status: parse(&row.get::<_, String>(2)?, OrderStatus::parse)?,
            total_price: Money(row.get(3)?),
            delivery_address: Address {
                id: row.get(4)?,
                street: row.get(5)?,
                city: row.get(6)?,
                state: row.get(7)?,
                zip_code: row.get(8)?,
            },
            created_at: row.get(9)?,
            completed_at: row.get(10)?,
            cancellation_reason: row.get(11)?,
            payment_reference: row.get(12)?,
            items: self.items(id)?,
        })
    }

    fn items(&self, order_id: u32) -> rusqlite::Result<Vec<OrderItem>> {
        let mut statement = self.conn.prepare(
            "SELECT id, pizza_id, pizza_name, size, crust, quantity, item_price_cents
             FROM order_items WHERE order_id = ?1 ORDER BY position",
        )?;
        let items: Vec<OrderItem> = statement
            .query_map([order_id], |row| {
                Ok(OrderItem {
                    id: row.get(0)?,
                    pizza_id: row.get(1)?,
                    pizza_name: row.get(2)?,
                    size: parse(&row.get::<_, String>(3)?, PizzaSize::parse)?,
                    crust: parse(&row.get::<_, String>(4)?, CrustType::parse)?,
                    quantity: row.get(5)?,
                    item_price: Money(row.get(6)?),
                    toppings: Vec::new(),
                })
            })?
            .collect::<Result<_, _>>()?;
        let mut toppings = self.conn.prepare(
            "SELECT topping_id, name, price_cents, category FROM order_item_toppings WHERE item_id = ?1 ORDER BY position",
        )?;
        items
            .into_iter()
            .map(|mut item| {
                item.toppings = toppings
                    .query_map([item.id], |row| {
                        Ok(Topping {
                            id: row.get(0)?,
                            name: row.get(1)?,
                            price: Money(row.get(2)?),
                            category: parse(&row.get::<_, String>(3)?, ToppingCategory::parse)?,
                            is_available: true,
                        })
                    })?
                    .collect::<Result<_, _>>()?;
                Ok(item)
            })
            .collect()
    }

    fn write_order(&self, order: &Order) -> rusqlite::Result<u32> {
        let tx = self.conn.unchecked_transaction()?;
        let id = if order.id == 0 {
            tx.execute(
                "INSERT INTO orders (customer_id, status, total_cents, address_id, created_at, completed_at,
                 cancellation_reason, payment_reference) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    order.customer_id,
                    order.status.name(),
                    order.total_price.0,
                    order.delivery_address.id,
                    order.created_at,
                    order.completed_at,
                    order.cancellation_reason,
                    order.payment_reference
                ],
            )?;
            tx.last_insert_rowid() as u32
        } else {
            let changed = tx.execute(
                "UPDATE orders SET customer_id = ?2, status = ?3, total_cents = ?4, address_id = ?5, created_at = ?6,
                 completed_at = ?7, cancellation_reason = ?8, payment_reference = ?9 WHERE id = ?1",
                params![
                    order.id,
                    order.customer_id,
                    order.status.name(),
                    order.total_price.0,
                    order.delivery_address.id,
                    order.created_at,
                    order.completed_at,
                    order.cancellation_reason,
                    order.payment_reference
                ],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.execute(
                "DELETE FROM order_item_toppings WHERE item_id IN (SELECT id FROM order_items WHERE order_id = ?1)",
                [order.id],
            )?;
            tx.execute("DELETE FROM order_items WHERE order_id = ?1", [order.id])?;
            order.id
        };
        for (position, item) in order.items.iter().enumerate() {
            tx.execute(
                "INSERT INTO order_items (order_id, position, pizza_id, pizza_name, size, crust, quantity, item_price_cents)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    id,
                    position as i64,
                    item.pizza_id,
                    item.pizza_name,
                    item.size.name(),
                    item.crust.name(),
                    item.quantity,
                    item.item_price.0
                ],
            )?;
            let item_id = tx.last_insert_rowid();
            for (slot, topping) in item.toppings.iter().enumerate() {
                tx.execute(
                    "INSERT INTO order_item_toppings (item_id, position, topping_id, name, price_cents, category)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![item_id, slot as i64, topping.id, topping.name, topping.price.0, topping.category.name()],
                )?;
            }
        }
        tx.commit()?;
        Ok(id)
    }

    fn write_pizza(&self, pizza: &Pizza) -> rusqlite::Result<u32> {
        let (is_specialty, is_signature) = match &pizza.specialty {
            Some(recipe) => (true, recipe.is_signature),
            None => (false, false),
        };
        let tx = self.conn.unchecked_transaction()?;
        let id = if pizza.id == 0 {
            tx.execute(
                "INSERT INTO pizzas (name, description, base_price_cents, size, crust, is_available, is_specialty, is_signature)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    pizza.name,
                    pizza.description,
                    pizza.base_price.0,
                    pizza.size.name(),
                    pizza.crust.name(),
                    pizza.is_available,
                    is_specialty,
                    is_signature
                ],
            )?;
            tx.last_insert_rowid() as u32
        } else {
            let changed = tx.execute(
                "UPDATE pizzas SET name = ?2, description = ?3, base_price_cents = ?4, size = ?5, crust = ?6,
                 is_available = ?7, is_specialty = ?8, is_signature = ?9 WHERE id = ?1",
                params![
                    pizza.id,
                    pizza.name,
                    pizza.description,
                    pizza.base_price.0,
                    pizza.size.name(),
                    pizza.crust.name(),
                    pizza.is_available,
                    is_specialty,
                    is_signature
                ],
            )?;
            if changed == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.execute("DELETE FROM pizza_recipe WHERE pizza_id = ?1", [pizza.id])?;
            pizza.id
        };
        if let Some(recipe) = &pizza.specialty {
            for (position, topping) in recipe.recipe_toppings.iter().enumerate() {
                tx.execute(
                    "INSERT INTO pizza_recipe (pizza_id, position, topping_id) VALUES (?1, ?2, ?3)",
                    params![id, position as i64, topping.id],
                )?;
            }
        }
        tx.commit()?;
        Ok(id)
    }
}

fn not_found_or_storage(error: rusqlite::Error, message: String) -> DomainError {
    match error {
        rusqlite::Error::QueryReturnedNoRows => DomainError::NotFound(message),
        other => storage(other),
    }
}

const ORDER_COLUMNS: &str = "SELECT o.id, o.customer_id, o.status, o.total_cents, a.id, a.street, a.city, a.state,
    a.zip_code, o.created_at, o.completed_at, o.cancellation_reason, o.payment_reference
    FROM orders o JOIN addresses a ON a.id = o.address_id";

impl OrderRepository for Store {
    fn save(&self, order: &Order) -> Result<Order, DomainError> {
        let id = self.write_order(order).map_err(|e| not_found_or_storage(e, format!("Order {} was not found.", order.id)))?;
        self.get_by_id(id)?.ok_or_else(|| DomainError::Storage(format!("Order {id} vanished after saving.")))
    }

    fn get_by_id(&self, id: u32) -> Result<Option<Order>, DomainError> {
        self.conn
            .query_row(&format!("{ORDER_COLUMNS} WHERE o.id = ?1"), [id], |row| self.load_order(row))
            .optional()
            .map_err(storage)
    }

    fn list(&self, status: Option<OrderStatus>) -> Result<Vec<Order>, DomainError> {
        let mut statement = self
            .conn
            .prepare(&format!("{ORDER_COLUMNS} WHERE ?1 IS NULL OR o.status = ?1 ORDER BY o.id DESC"))
            .map_err(storage)?;
        let rows = statement.query_map([status.map(OrderStatus::name)], |row| self.load_order(row)).map_err(storage)?;
        rows.collect::<Result<_, _>>().map_err(storage)
    }
}

impl MenuRepository for Store {
    fn pizzas(&self) -> Result<Vec<Pizza>, DomainError> {
        self.pizzas_where("", None).map_err(storage)
    }

    fn toppings(&self) -> Result<Vec<Topping>, DomainError> {
        self.toppings_where("", None).map_err(storage)
    }

    fn pizza(&self, id: u32) -> Result<Option<Pizza>, DomainError> {
        self.pizzas_where("WHERE id = ?1", Some(id)).map(|mut found| found.pop()).map_err(storage)
    }

    fn save_pizza(&self, pizza: &Pizza) -> Result<Pizza, DomainError> {
        let id = self.write_pizza(pizza).map_err(|e| not_found_or_storage(e, format!("Pizza {} was not found.", pizza.id)))?;
        self.pizza(id)?.ok_or_else(|| DomainError::Storage(format!("Pizza {id} vanished after saving.")))
    }
}

impl CustomerRepository for Store {
    fn register(&self, email: &str, name: &str, phone: Option<&str>, address: &Address) -> Result<(u32, Address), DomainError> {
        let run = || -> rusqlite::Result<(u32, Address)> {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute(
                "INSERT INTO customers (email, name, phone) VALUES (?1, ?2, ?3)
                 ON CONFLICT(email) DO UPDATE SET name = excluded.name, phone = COALESCE(excluded.phone, customers.phone)",
                params![email, name, phone],
            )?;
            let customer_id: u32 = tx.query_row("SELECT id FROM customers WHERE email = ?1", [email], |row| row.get(0))?;
            let existing: Option<u32> = tx
                .query_row(
                    "SELECT id FROM addresses WHERE customer_id = ?1 AND street = ?2 AND city = ?3 AND state = ?4 AND zip_code = ?5",
                    params![customer_id, address.street, address.city, address.state, address.zip_code],
                    |row| row.get(0),
                )
                .optional()?;
            let address_id = match existing {
                Some(id) => id,
                None => {
                    tx.execute(
                        "INSERT INTO addresses (customer_id, street, city, state, zip_code) VALUES (?1, ?2, ?3, ?4, ?5)",
                        params![customer_id, address.street, address.city, address.state, address.zip_code],
                    )?;
                    tx.last_insert_rowid() as u32
                }
            };
            tx.commit()?;
            Ok((customer_id, Address { id: address_id, ..address.clone() }))
        };
        run().map_err(storage)
    }
}

/// The simulated PayGate (decision-pizzashop-rust-realization): `Stub`
/// approves every request; `FaultInject` declines charges and refunds with
/// `card_declined`. The mode is read from the settings table on every call.
pub struct PayGate<'a>(pub &'a Store);

impl PaymentGateway for PayGate<'_> {
    fn charge(&self, order_id: u32, amount: Money, _payment_method: &str) -> Result<String, PaymentFailure> {
        match self.0.paygate_mode() {
            Ok(PayGateMode::Stub) => Ok(format!("pg_ch_{order_id}_{}", amount.0)),
            Ok(PayGateMode::FaultInject) => Err(PaymentFailure("card_declined".into())),
            Err(error) => Err(PaymentFailure(error.to_string())),
        }
    }

    fn refund(&self, _reference: &str, _amount: Money) -> Result<(), PaymentFailure> {
        match self.0.paygate_mode() {
            Ok(PayGateMode::Stub) => Ok(()),
            Ok(PayGateMode::FaultInject) => Err(PaymentFailure("card_declined".into())),
            Err(error) => Err(PaymentFailure(error.to_string())),
        }
    }
}

/// Records each notification in the outbox table instead of sending email.
pub struct Outbox<'a>(pub &'a Store);

impl Notifier for Outbox<'_> {
    fn notify(&self, order: &Order, event: &str) -> Result<(), DomainError> {
        let conn = &self.0.conn;
        let email: String = conn
            .query_row("SELECT email FROM customers WHERE id = ?1", [order.customer_id], |row| row.get(0))
            .map_err(storage)?;
        conn.execute(
            "INSERT INTO notifications (order_id, email, event, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![order.id, email, event, SystemClock.now()],
        )
        .map(|_| ())
        .map_err(storage)
    }
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> String {
        let seconds = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        format_timestamp(seconds)
    }
}
