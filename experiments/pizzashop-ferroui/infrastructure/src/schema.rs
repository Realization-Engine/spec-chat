//! Schema version 1. CHECK constraints repeat the domain invariants so a
//! write that bypasses the domain still cannot store an invalid row.

pub const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS toppings (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    price_cents INTEGER NOT NULL CHECK (price_cents BETWEEN 50 AND 499),
    category TEXT NOT NULL,
    is_available INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS pizzas (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    base_price_cents INTEGER NOT NULL CHECK (base_price_cents BETWEEN 599 AND 4999),
    size TEXT NOT NULL,
    crust TEXT NOT NULL,
    is_available INTEGER NOT NULL,
    is_specialty INTEGER NOT NULL,
    is_signature INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS pizza_recipe (
    pizza_id INTEGER NOT NULL REFERENCES pizzas(id),
    position INTEGER NOT NULL,
    topping_id INTEGER NOT NULL REFERENCES toppings(id),
    PRIMARY KEY (pizza_id, position)
);
CREATE TABLE IF NOT EXISTS customers (
    id INTEGER PRIMARY KEY,
    email TEXT NOT NULL UNIQUE COLLATE NOCASE,
    name TEXT NOT NULL,
    phone TEXT
);
CREATE TABLE IF NOT EXISTS addresses (
    id INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL REFERENCES customers(id),
    street TEXT NOT NULL,
    city TEXT NOT NULL,
    state TEXT NOT NULL,
    zip_code TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS orders (
    id INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL REFERENCES customers(id),
    status TEXT NOT NULL,
    total_cents INTEGER NOT NULL CHECK (total_cents > 0),
    address_id INTEGER NOT NULL REFERENCES addresses(id),
    created_at TEXT NOT NULL,
    completed_at TEXT,
    cancellation_reason TEXT,
    payment_reference TEXT
);
CREATE TABLE IF NOT EXISTS order_items (
    id INTEGER PRIMARY KEY,
    order_id INTEGER NOT NULL REFERENCES orders(id),
    position INTEGER NOT NULL,
    pizza_id INTEGER NOT NULL,
    pizza_name TEXT NOT NULL,
    size TEXT NOT NULL,
    crust TEXT NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity BETWEEN 1 AND 20),
    item_price_cents INTEGER NOT NULL CHECK (item_price_cents > 0)
);
CREATE TABLE IF NOT EXISTS order_item_toppings (
    item_id INTEGER NOT NULL REFERENCES order_items(id),
    position INTEGER NOT NULL,
    topping_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    price_cents INTEGER NOT NULL,
    category TEXT NOT NULL,
    PRIMARY KEY (item_id, position)
);
CREATE TABLE IF NOT EXISTS notifications (
    id INTEGER PRIMARY KEY,
    order_id INTEGER NOT NULL,
    email TEXT NOT NULL,
    event TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS orders_by_status ON orders(status);
CREATE INDEX IF NOT EXISTS items_by_order ON order_items(order_id);
"#;
