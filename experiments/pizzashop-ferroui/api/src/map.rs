//! Conversions between the shared wire model and the domain. Enums cross the
//! boundary by name, so the shared crate never depends on the domain.

use pizzashop_domain as d;
use pizzashop_shared as s;

pub fn enum_in<T>(name: &str, parse: fn(&str) -> Option<T>) -> Result<T, d::DomainError> {
    parse(name).ok_or_else(|| d::DomainError::Validation(format!("Unknown value '{name}'.")))
}

fn enum_out<T>(name: &str, parse: fn(&str) -> Option<T>) -> T {
    parse(name).expect("shared and domain enums list the same names")
}

pub fn size_in(size: s::PizzaSize) -> d::PizzaSize {
    enum_out(size.name(), d::PizzaSize::parse)
}

pub fn crust_in(crust: s::CrustType) -> d::CrustType {
    enum_out(crust.name(), d::CrustType::parse)
}

pub fn topping(topping: &d::Topping) -> s::ToppingDto {
    s::ToppingDto {
        id: topping.id,
        name: topping.name.clone(),
        price_cents: topping.price.cents(),
        category: enum_out(topping.category.name(), s::ToppingCategory::parse),
    }
}

pub fn pizza(pizza: &d::Pizza) -> s::PizzaDto {
    s::PizzaDto {
        id: pizza.id,
        name: pizza.name.clone(),
        description: pizza.description.clone(),
        base_price_cents: pizza.base_price.cents(),
        size: enum_out(pizza.size.name(), s::PizzaSize::parse),
        crust: enum_out(pizza.crust.name(), s::CrustType::parse),
        is_available: pizza.is_available,
        is_specialty: pizza.specialty.is_some(),
        is_signature: pizza.specialty.as_ref().is_some_and(|r| r.is_signature),
        recipe_toppings: pizza.specialty.iter().flat_map(|r| r.recipe_toppings.iter()).map(topping).collect(),
    }
}

pub fn menu(menu: &d::Menu) -> s::MenuDto {
    s::MenuDto {
        specialty: menu.specialty.iter().map(pizza).collect(),
        custom: menu.custom.iter().map(pizza).collect(),
        toppings: menu.toppings.iter().map(topping).collect(),
    }
}

pub fn item_request(item: &s::ItemRequestDto) -> d::ItemRequest {
    d::ItemRequest {
        pizza_id: item.pizza_id,
        size: size_in(item.size),
        crust: crust_in(item.crust),
        topping_ids: item.topping_ids.clone(),
        quantity: item.quantity,
    }
}

pub fn address_in(address: &s::AddressDto) -> d::Address {
    d::Address {
        id: 0,
        street: address.street.trim().to_owned(),
        city: address.city.trim().to_owned(),
        state: address.state.trim().to_owned(),
        zip_code: address.zip_code.trim().to_owned(),
    }
}

pub fn checkout(request: &s::PlaceOrderRequest) -> d::CheckoutRequest {
    d::CheckoutRequest {
        email: request.email.clone(),
        name: request.name.clone(),
        phone: request.phone.clone(),
        address: address_in(&request.address),
        items: request.items.iter().map(item_request).collect(),
        payment_method: request.payment_method.clone(),
    }
}

pub fn order(order: &d::Order) -> s::OrderDto {
    let address = &order.delivery_address;
    s::OrderDto {
        id: order.id,
        customer_id: order.customer_id,
        status: enum_out(order.status.name(), s::OrderStatus::parse),
        items: order
            .items
            .iter()
            .map(|item| s::OrderItemDto {
                pizza_id: item.pizza_id,
                pizza_name: item.pizza_name.clone(),
                size: enum_out(item.size.name(), s::PizzaSize::parse),
                crust: enum_out(item.crust.name(), s::CrustType::parse),
                toppings: item.toppings.iter().map(|t| t.name.clone()).collect(),
                quantity: item.quantity,
                item_price_cents: item.item_price.cents(),
                line_total_cents: item.line_total().cents(),
            })
            .collect(),
        total_cents: order.total_price.cents(),
        address: s::AddressDto {
            street: address.street.clone(),
            city: address.city.clone(),
            state: address.state.clone(),
            zip_code: address.zip_code.clone(),
        },
        created_at: order.created_at.clone(),
        completed_at: order.completed_at.clone(),
        cancellation_reason: order.cancellation_reason.clone(),
    }
}

pub fn draft(draft: &s::PizzaDraftDto) -> d::PizzaDraft {
    d::PizzaDraft {
        name: draft.name.clone(),
        description: draft.description.clone(),
        base_price: d::Money(draft.base_price_cents),
        size: size_in(draft.size),
        crust: crust_in(draft.crust),
        is_available: draft.is_available,
    }
}
