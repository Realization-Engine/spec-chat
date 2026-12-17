//! The order and menu contracts of PizzaShop.spec.md: BrowseMenu, PlaceOrder
//! with ProcessPayment, CancelOrder, UpdateOrderStatus, and ManageMenu.

use crate::error::invalid;
use crate::model::*;
use crate::ports::*;
use crate::pricing::item_price;
use crate::DomainError;
use std::collections::HashSet;

pub struct Shop<'a> {
    pub orders: &'a dyn OrderRepository,
    pub menu: &'a dyn MenuRepository,
    pub customers: &'a dyn CustomerRepository,
    pub payments: &'a dyn PaymentGateway,
    pub notifier: &'a dyn Notifier,
    pub clock: &'a dyn Clock,
}

#[derive(Clone, Debug, Default)]
pub struct MenuFilter {
    pub size: Option<PizzaSize>,
    pub crust: Option<CrustType>,
    pub category: Option<ToppingCategory>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    pub specialty: Vec<Pizza>,
    pub custom: Vec<Pizza>,
    pub toppings: Vec<Topping>,
}

#[derive(Clone, Debug)]
pub struct ItemRequest {
    pub pizza_id: u32,
    pub size: PizzaSize,
    pub crust: CrustType,
    pub topping_ids: Vec<u32>,
    pub quantity: u32,
}

#[derive(Clone, Debug)]
pub struct CheckoutRequest {
    pub email: String,
    pub name: String,
    pub phone: Option<String>,
    pub address: Address,
    pub items: Vec<ItemRequest>,
    pub payment_method: String,
}

#[derive(Clone, Debug)]
pub struct PizzaDraft {
    pub name: String,
    pub description: String,
    pub base_price: Money,
    pub size: PizzaSize,
    pub crust: CrustType,
    pub is_available: bool,
}

impl<'a> Shop<'a> {
    /// BrowseMenu: available pizzas, specialty first, with available toppings.
    pub fn browse_menu(&self, filter: &MenuFilter) -> Result<Menu, DomainError> {
        let toppings: Vec<Topping> = self
            .menu
            .toppings()?
            .into_iter()
            .filter(|t| t.is_available && filter.category.is_none_or(|c| t.category == c))
            .collect();
        let (mut specialty, mut custom) = (Vec::new(), Vec::new());
        for pizza in self.menu.pizzas()? {
            if !pizza.is_available
                || filter.size.is_some_and(|s| pizza.size != s)
                || filter.crust.is_some_and(|c| pizza.crust != c)
            {
                continue;
            }
            match &pizza.specialty {
                Some(recipe) => {
                    if filter.category.is_none_or(|c| recipe.recipe_toppings.iter().any(|t| t.category == c)) {
                        specialty.push(pizza);
                    }
                }
                None => custom.push(pizza),
            }
        }
        Ok(Menu { specialty, custom, toppings })
    }

    pub fn available_pizza(&self, id: u32) -> Result<Pizza, DomainError> {
        match self.menu.pizza(id)? {
            Some(pizza) if pizza.is_available => Ok(pizza),
            _ => Err(DomainError::NotFound(format!("Pizza {id} is not on the menu."))),
        }
    }

    /// Prices one cart line; the API's quote endpoint and PlaceOrder share it.
    pub fn quote(&self, request: &ItemRequest) -> Result<OrderItem, DomainError> {
        let pizza = self.available_pizza(request.pizza_id)?;
        let toppings = match &pizza.specialty {
            Some(recipe) => {
                let recipe_ids: HashSet<u32> = recipe.recipe_toppings.iter().map(|t| t.id).collect();
                let requested: HashSet<u32> = request.topping_ids.iter().copied().collect();
                if !request.topping_ids.is_empty() && requested != recipe_ids {
                    return Err(invalid(format!("{} has a fixed recipe; its toppings cannot be changed.", pizza.name)));
                }
                recipe.recipe_toppings.clone()
            }
            None => {
                let available = self.menu.toppings()?;
                let mut seen = HashSet::new();
                let mut chosen = Vec::new();
                for id in &request.topping_ids {
                    if !seen.insert(*id) {
                        return Err(invalid("A topping can be selected only once."));
                    }
                    match available.iter().find(|t| t.id == *id && t.is_available) {
                        Some(topping) => chosen.push(topping.clone()),
                        None => return Err(invalid(format!("Topping {id} is not available."))),
                    }
                }
                chosen
            }
        };
        let item = OrderItem {
            id: 0,
            pizza_id: pizza.id,
            pizza_name: pizza.name.clone(),
            size: request.size,
            crust: request.crust,
            item_price: item_price(&pizza, &toppings, request.size),
            toppings,
            quantity: request.quantity,
        };
        item.validate()?;
        Ok(item)
    }

    /// PlaceOrder then ProcessPayment: the order is stored Pending (gaining
    /// its ID), charged, and stored again as Confirmed or Cancelled.
    pub fn place_order(&self, request: &CheckoutRequest) -> Result<Order, DomainError> {
        let customer = Customer {
            id: 0,
            email: request.email.trim().to_owned(),
            name: request.name.trim().to_owned(),
            phone: request.phone.as_deref().map(str::trim).filter(|p| !p.is_empty()).map(str::to_owned),
            addresses: Vec::new(),
        };
        customer.validate()?;
        request.address.validate()?;
        if request.items.is_empty() {
            return Err(invalid("The cart is empty."));
        }
        if request.payment_method.trim().is_empty() {
            return Err(invalid("Payment information is required."));
        }
        let items = request.items.iter().map(|item| self.quote(item)).collect::<Result<Vec<_>, _>>()?;
        let (customer_id, address) =
            self.customers.register(&customer.email, &customer.name, customer.phone.as_deref(), &request.address)?;
        let pending = Order {
            id: 0,
            customer_id,
            total_price: items.iter().map(OrderItem::line_total).sum(),
            items,
            status: OrderStatus::Pending,
            delivery_address: address,
            created_at: self.clock.now(),
            completed_at: None,
            cancellation_reason: None,
            payment_reference: None,
        };
        pending.validate()?;
        let mut order = self.orders.save(&pending)?;
        match self.payments.charge(order.id, order.total_price, request.payment_method.trim()) {
            Ok(reference) => {
                order.status = OrderStatus::Confirmed;
                order.payment_reference = Some(reference);
            }
            Err(PaymentFailure(reason)) => {
                order.status = OrderStatus::Cancelled;
                order.cancellation_reason = Some(format!("Payment failed: {reason}"));
            }
        }
        let order = self.orders.save(&order)?;
        self.notifier.notify(&order, order.status.name())?;
        Ok(order)
    }

    pub fn order(&self, id: u32) -> Result<Order, DomainError> {
        self.orders.get_by_id(id)?.ok_or_else(|| DomainError::NotFound(format!("Order {id} was not found.")))
    }

    pub fn list_orders(&self, status: Option<OrderStatus>) -> Result<Vec<Order>, DomainError> {
        self.orders.list(status)
    }

    /// CancelOrder: only Pending or Confirmed; a paid order is refunded first,
    /// and a failed refund leaves the order unchanged.
    pub fn cancel_order(&self, id: u32, reason: &str) -> Result<Order, DomainError> {
        let mut order = self.order(id)?;
        if !matches!(order.status, OrderStatus::Pending | OrderStatus::Confirmed) {
            return Err(DomainError::InvalidTransition(format!(
                "Order {id} is {} and can no longer be cancelled.",
                order.status
            )));
        }
        let reason = reason.trim();
        if reason.is_empty() {
            return Err(invalid("A cancellation reason is required."));
        }
        if order.status == OrderStatus::Confirmed {
            if let Some(reference) = &order.payment_reference {
                self.payments
                    .refund(reference, order.total_price)
                    .map_err(|PaymentFailure(m)| DomainError::Payment(format!("Refund failed: {m}")))?;
            }
        }
        order.status = OrderStatus::Cancelled;
        order.cancellation_reason = Some(reason.to_owned());
        let order = self.orders.save(&order)?;
        self.notifier.notify(&order, order.status.name())?;
        Ok(order)
    }

    /// UpdateOrderStatus: one step forward. Pending waits for payment;
    /// Delivered and Cancelled are final.
    pub fn advance_order(&self, id: u32) -> Result<Order, DomainError> {
        let mut order = self.order(id)?;
        let next = match order.status {
            OrderStatus::Pending => None,
            status => status.next(),
        };
        let Some(next) = next else {
            return Err(DomainError::InvalidTransition(format!("Order {id} is {} and cannot advance.", order.status)));
        };
        order.status = next;
        if next == OrderStatus::Delivered {
            order.completed_at = Some(self.clock.now());
        }
        order.validate()?;
        let order = self.orders.save(&order)?;
        self.notifier.notify(&order, order.status.name())?;
        Ok(order)
    }

    /// ManageMenu (admin): every pizza, including disabled ones.
    pub fn all_pizzas(&self) -> Result<Vec<Pizza>, DomainError> {
        self.menu.pizzas()
    }

    pub fn add_pizza(&self, draft: &PizzaDraft) -> Result<Pizza, DomainError> {
        let pizza = apply(draft, Pizza { id: 0, specialty: None, ..placeholder() });
        pizza.validate()?;
        self.menu.save_pizza(&pizza)
    }

    /// Keeps a specialty pizza's recipe.
    pub fn update_pizza(&self, id: u32, draft: &PizzaDraft) -> Result<Pizza, DomainError> {
        let pizza = apply(draft, self.existing(id)?);
        pizza.validate()?;
        self.menu.save_pizza(&pizza)
    }

    /// Disabling keeps the record so past orders still resolve.
    pub fn disable_pizza(&self, id: u32) -> Result<Pizza, DomainError> {
        let mut pizza = self.existing(id)?;
        pizza.is_available = false;
        self.menu.save_pizza(&pizza)
    }

    fn existing(&self, id: u32) -> Result<Pizza, DomainError> {
        self.menu.pizza(id)?.ok_or_else(|| DomainError::NotFound(format!("Pizza {id} was not found.")))
    }
}

fn placeholder() -> Pizza {
    Pizza {
        id: 0,
        name: String::new(),
        description: String::new(),
        base_price: Money(0),
        size: PizzaSize::Medium,
        crust: CrustType::Classic,
        is_available: true,
        specialty: None,
    }
}

fn apply(draft: &PizzaDraft, pizza: Pizza) -> Pizza {
    Pizza {
        name: draft.name.trim().to_owned(),
        description: draft.description.trim().to_owned(),
        base_price: draft.base_price,
        size: draft.size,
        crust: draft.crust,
        is_available: draft.is_available,
        ..pizza
    }
}
