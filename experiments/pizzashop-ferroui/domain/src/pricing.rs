//! Size pricing from decision-pizzashop-rust-realization.spec.md.

use crate::model::{Money, Pizza, PizzaSize, Topping};

/// Factor in thousandths: Small 0.80, Medium 1.00, Large 1.25, ExtraLarge 1.60.
pub fn size_factor_permille(size: PizzaSize) -> i64 {
    match size {
        PizzaSize::Small => 800,
        PizzaSize::Medium => 1000,
        PizzaSize::Large => 1250,
        PizzaSize::ExtraLarge => 1600,
    }
}

/// Custom pizzas add their selected toppings; a specialty pizza's recipe is
/// included in its base price. Rounds half up to the cent.
pub fn item_price(pizza: &Pizza, toppings: &[Topping], size: PizzaSize) -> Money {
    let surcharge: i64 = if pizza.specialty.is_some() { 0 } else { toppings.iter().map(|t| t.price.0).sum() };
    let unscaled = pizza.base_price.0 + surcharge;
    Money((unscaled * size_factor_permille(size) + 500) / 1000)
}
