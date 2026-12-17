//! The starting menu, written once when the database is created.

use rusqlite::{params, Connection};

const TOPPINGS: &[(u32, &str, i64, &str)] = &[
    (1, "Pepperoni", 199, "Meat"),
    (2, "Italian Sausage", 199, "Meat"),
    (3, "Bacon", 249, "Meat"),
    (4, "Grilled Chicken", 249, "Meat"),
    (5, "Mushrooms", 99, "Vegetable"),
    (6, "Green Peppers", 99, "Vegetable"),
    (7, "Red Onions", 79, "Vegetable"),
    (8, "Black Olives", 99, "Vegetable"),
    (9, "Fresh Basil", 79, "Vegetable"),
    (10, "Extra Mozzarella", 149, "Cheese"),
    (11, "Parmesan", 129, "Cheese"),
    (12, "BBQ Drizzle", 69, "Sauce"),
];

/// (id, name, description, base cents, size, crust, specialty, signature, recipe)
type PizzaSeed = (u32, &'static str, &'static str, i64, &'static str, &'static str, bool, bool, &'static [u32]);

const PIZZAS: &[PizzaSeed] = &[
    (1, "Build Your Own", "Start from sauce and mozzarella, add any toppings.", 1099, "Medium", "Classic", false, false, &[]),
    (2, "Thin Crust Canvas", "A crisp thin base for your own toppings.", 999, "Medium", "Thin", false, false, &[]),
    (3, "Margherita", "Mozzarella, basil, and parmesan.", 1299, "Medium", "Thin", true, false, &[10, 9, 11]),
    (4, "Pepperoni Classic", "Double pepperoni with extra mozzarella.", 1399, "Medium", "Classic", true, false, &[1, 10]),
    (5, "Veggie Supreme", "Mushrooms, peppers, onions, and olives.", 1599, "Large", "Classic", true, true, &[5, 6, 7, 8]),
    (6, "Meat Lovers", "Pepperoni, sausage, bacon, and chicken.", 1799, "Large", "ThickCrust", true, true, &[1, 2, 3, 4]),
    (7, "BBQ Chicken", "Grilled chicken, red onions, and BBQ drizzle.", 1599, "Medium", "Stuffed", true, false, &[4, 7, 12]),
];

pub fn seed(conn: &Connection) -> rusqlite::Result<()> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM pizzas", [], |row| row.get(0))?;
    if count > 0 {
        return Ok(());
    }
    for (id, name, price, category) in TOPPINGS {
        conn.execute(
            "INSERT INTO toppings (id, name, price_cents, category, is_available) VALUES (?1, ?2, ?3, ?4, 1)",
            params![id, name, price, category],
        )?;
    }
    for (id, name, description, price, size, crust, specialty, signature, recipe) in PIZZAS {
        conn.execute(
            "INSERT INTO pizzas (id, name, description, base_price_cents, size, crust, is_available, is_specialty, is_signature)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?8)",
            params![id, name, description, price, size, crust, specialty, signature],
        )?;
        for (position, topping) in recipe.iter().enumerate() {
            conn.execute(
                "INSERT INTO pizza_recipe (pizza_id, position, topping_id) VALUES (?1, ?2, ?3)",
                params![id, position as i64, topping],
            )?;
        }
    }
    Ok(())
}
