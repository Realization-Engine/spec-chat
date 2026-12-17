//! The seven pages of PizzaShop.Client.spec.md as FerroUI components. Each
//! page reads the API through `use_memo`, so a change of a filter, slider,
//! or selection fetches again; prices shown are always API values.

use crate::api::ApiClient;
use crate::state::{self, money, CartLine, Session, TRACKED, WINDOW_DAYS};
use ferroui_base::layout::{HorizontalAlignment, Orientation, VerticalAlignment};
use ferroui_base::media::{FontWeight, SweepDirection, TextWrapping};
use ferroui_view::prelude::*;
use pizzashop_shared as s;
use std::f64::consts::PI;

const ACCENT: u32 = 0xB83F45;
const MUTED: u32 = 0xE8E8E8;
const ERROR: u32 = 0xC42B1C;
const PALETTE: [u32; 8] = [0xB83F45, 0xE3A33B, 0x4C8C4A, 0x3A6EA5, 0x8E5BA8, 0x2A9D8F, 0xD1495B, 0x6D6875];

fn api() -> ApiClient {
    ApiClient::from_env(false)
}

fn admin_api() -> ApiClient {
    ApiClient::from_env(true)
}

#[component(rerender)]
pub fn App(session: Option<Signal<Session>>, #[prop(default = String::from("/menu"))] path: String) -> Element {
    let session = use_hook(move || session.unwrap_or_else(|| signal(Session::default())));
    let id = |m: &RouteMatch| m.param("id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
    let routes = vec![
        route("/menu", move |_| rsx! { MenuPage { session } }),
        route("/pizza/:id", move |m| rsx! { PizzaBuilderPage { session, id: id(m) } }),
        route("/cart", move |_| rsx! { CartPage { session } }),
        route("/checkout", move |_| rsx! { CheckoutPage { session } }),
        route("/orders/:id", move |m| rsx! { OrderTrackingPage { session, id: id(m) } }),
        route("/admin", move |_| rsx! { AdminDashboardPage { session } }),
        route("/admin/orders", move |_| rsx! { AdminOrdersPage { session } }),
        route("*", move |_| rsx! { MenuPage { session } }),
    ];
    rsx! {
        Border { padding: (16.0, 12.0, 16.0, 0.0), {router(&path, routes)} }
    }
}

/// The page frame: the navigation bar above a scrolling body.
fn page(session: Signal<Session>, title: &str, body: Element) -> Element {
    rsx! {
        Grid { row_definitions: [auto(), star(1.0)],
            NavBar { session }
            ScrollViewer { Grid.row: 1,
                StackPanel { spacing: 12.0, margin: (0.0, 12.0, 16.0, 24.0),
                    TextBlock { name: "PageTitle", text: title.to_owned(), font_size: 24.0, font_weight: FontWeight::SemiBold }
                    {body}
                }
            }
        }
    }
}

#[component(rerender)]
fn NavBar(session: Signal<Session>) -> Element {
    let router = use_router();
    let (count, admin, last) = session.with(|s| (s.cart.pizza_count(), s.admin, s.last_order));
    let mut links = vec![nav_link("Menu", "/menu".into(), router), nav_link(&format!("Cart ({count})"), "/cart".into(), router)];
    if let Some(id) = last {
        links.push(nav_link(&format!("Order #{id}"), format!("/orders/{id}"), router));
    }
    if admin {
        links.push(nav_link("Dashboard", "/admin".into(), router));
        links.push(nav_link("All orders", "/admin/orders".into(), router));
    }
    rsx! {
        StackPanel { spacing: 8.0,
            Grid { column_definitions: [auto(), star(1.0), auto()],
                TextBlock { name: "Brand", text: "PizzaShop", font_size: 28.0, font_weight: FontWeight::Bold,
                    foreground: rgb(ACCENT), vertical_alignment: VerticalAlignment::Center }
                {stack(Orientation::Horizontal, 6.0, links).grid_column(1).margin((24.0, 0.0, 0.0, 0.0)).vertical_alignment(VerticalAlignment::Center).into_element()}
                CheckBox { name: "AdminMode", Grid.column: 2, is_checked: admin, vertical_alignment: VerticalAlignment::Center,
                    on_click: move |_| session.update(|s| s.admin = !s.admin), "Admin mode" }
            }
            Separator {}
        }
    }
}

fn nav_link(label: &str, path: String, router: Router) -> Element {
    rsx! { Button { name: format!("Nav{}", label.split(' ').next().unwrap_or(label)), on_click: move |_| router.navigate(&path), {label.to_owned()} } }
}

fn stack(orientation: Orientation, spacing: f64, children: Vec<Element>) -> El<ferroui_controls::StackPanel> {
    stack_panel().orientation(orientation).spacing(spacing).children(children)
}

fn wrap(children: Vec<Element>) -> Element {
    wrap_panel().children(children).into_element()
}

fn chip(label: String, selected: bool, on_click: impl Fn() + 'static) -> Element {
    rsx! {
        Button { background: if selected { rgb(ACCENT) } else { rgb(MUTED) },
            foreground: if selected { rgb(0xFFFFFF) } else { rgb(0x202020) },
            margin: (0.0, 0.0, 6.0, 6.0), on_click: move |_| on_click(), {label} }
    }
}

fn error_text(message: &str) -> Element {
    rsx! { TextBlock { name: "Error", text: message.to_owned(), foreground: rgb(ERROR), text_wrapping: TextWrapping::Wrap } }
}

fn note(message: &str) -> Element {
    rsx! { TextBlock { text: message.to_owned(), opacity: 0.7, text_wrapping: TextWrapping::Wrap } }
}

fn heading(text: &str) -> Element {
    rsx! { TextBlock { text: text.to_owned(), font_size: 16.0, font_weight: FontWeight::SemiBold, margin: (0.0, 8.0, 0.0, 0.0) } }
}

/// A row of chips over `options`; clicking the selected chip clears it.
fn filter_row<T: Copy + PartialEq + 'static>(label: &str, options: &[T], selected: Signal<Option<T>>, name: fn(T) -> &'static str) -> Element {
    let current = selected.get();
    let mut chips = vec![rsx! { TextBlock { text: label.to_owned(), width: 90.0, vertical_alignment: VerticalAlignment::Center } }];
    chips.extend(options.iter().map(|&option| {
        chip(name(option).to_owned(), current == Some(option), move || {
            selected.update(|value| *value = if *value == Some(option) { None } else { Some(option) })
        })
    }));
    wrap(chips)
}

fn card(width: f64, children: Vec<Element>) -> Element {
    rsx! {
        Border { width: width, padding: 12.0, margin: (0.0, 0.0, 12.0, 12.0), corner_radius: 6.0,
            border_thickness: 1.0, border_brush: rgb(0xD0D0D0),
            {stack(Orientation::Vertical, 4.0, children).into_element()}
        }
    }
}

// MenuPage: available pizzas, specialty first, filtered by size, crust, and
// topping category.
#[component(rerender)]
fn MenuPage(session: Signal<Session>) -> Element {
    let router = use_router();
    let size = use_signal(|| None::<s::PizzaSize>);
    let crust = use_signal(|| None::<s::CrustType>);
    let category = use_signal(|| None::<s::ToppingCategory>);
    let menu = use_memo(move || api().menu(size.get(), crust.get(), category.get()));

    let mut parts = vec![
        filter_row("Size", s::PizzaSize::ALL, size, s::PizzaSize::label),
        filter_row("Crust", s::CrustType::ALL, crust, s::CrustType::label),
        filter_row("Toppings", s::ToppingCategory::ALL, category, s::ToppingCategory::label),
    ];
    match menu.get() {
        Err(message) => parts.push(error_text(&message)),
        Ok(menu) => {
            parts.push(heading("Specialty pizzas"));
            parts.push(pizza_cards(&menu.specialty, router));
            parts.push(heading("Build your own"));
            parts.push(pizza_cards(&menu.custom, router));
            parts.push(heading("Toppings"));
            parts.push(wrap(
                menu.toppings
                    .iter()
                    .map(|t| rsx! { TextBlock { text: format!("{} {} ({})", t.name, money(t.price_cents), t.category.label()), margin: (0.0, 0.0, 18.0, 4.0) } })
                    .collect(),
            ));
        }
    }
    page(session, "Menu", stack(Orientation::Vertical, 4.0, parts).into_element())
}

fn pizza_cards(pizzas: &[s::PizzaDto], router: Router) -> Element {
    if pizzas.is_empty() {
        return note("No pizzas match these filters.");
    }
    wrap(
        pizzas
            .iter()
            .map(|pizza| {
                let id = pizza.id;
                let mut lines = vec![
                    rsx! { TextBlock { text: if pizza.is_signature { format!("{}  (signature)", pizza.name) } else { pizza.name.clone() },
                        font_size: 16.0, font_weight: FontWeight::SemiBold } },
                    rsx! { TextBlock { text: pizza.description.clone(), text_wrapping: TextWrapping::Wrap, opacity: 0.8 } },
                    rsx! { TextBlock { text: format!("{}, {} crust, {}", pizza.size.label(), pizza.crust.label(), money(pizza.base_price_cents)) } },
                ];
                if pizza.is_specialty {
                    let names: Vec<&str> = pizza.recipe_toppings.iter().map(|t| t.name.as_str()).collect();
                    lines.push(rsx! { TextBlock { text: format!("Recipe: {}", names.join(", ")), text_wrapping: TextWrapping::Wrap, font_size: 12.0 } });
                }
                lines.push(rsx! { Button { name: format!("Choose-{id}"), margin: (0.0, 6.0, 0.0, 0.0),
                    on_click: move |_| router.navigate(&format!("/pizza/{id}")), if pizza.is_specialty { "Order" } else { "Customize" } } });
                card(250.0, lines)
            })
            .collect(),
    )
}

// PizzaBuilderPage: size, crust, toppings, and quantity, with the API quote
// as the running price.
#[component(rerender)]
fn PizzaBuilderPage(session: Signal<Session>, id: u32) -> Element {
    let router = use_router();
    let pizza = use_memo(move || api().pizza(id));
    let toppings = use_memo(move || api().menu(None, None, None).map(|m| m.toppings));
    let size = use_signal(|| None::<s::PizzaSize>);
    let crust = use_signal(|| None::<s::CrustType>);
    let chosen = use_signal(Vec::<u32>::new);
    let quantity = use_signal(|| 1u32);
    let message = use_signal(|| None::<String>);

    let request = move || -> Option<s::ItemRequestDto> {
        let pizza = pizza.get().ok()?;
        Some(s::ItemRequestDto {
            pizza_id: pizza.id,
            size: size.get().unwrap_or(pizza.size),
            crust: crust.get().unwrap_or(pizza.crust),
            topping_ids: if pizza.is_specialty { Vec::new() } else { chosen.get() },
            quantity: quantity.get(),
        })
    };
    let quote = use_memo(move || request().map(|r| api().quote(&r)));

    let pizza = match pizza.get() {
        Ok(pizza) => pizza,
        Err(message) => return page(session, "Pizza", error_text(&message)),
    };
    let current = request().expect("pizza loaded");
    let mut parts = vec![note(&pizza.description)];

    let size_chips: Vec<Element> = s::PizzaSize::ALL
        .iter()
        .map(|&option| chip(option.label().into(), current.size == option, move || size.set(Some(option))))
        .collect();
    let crust_chips: Vec<Element> = s::CrustType::ALL
        .iter()
        .map(|&option| chip(option.label().into(), current.crust == option, move || crust.set(Some(option))))
        .collect();
    parts.push(heading("Size"));
    parts.push(wrap(size_chips));
    parts.push(heading("Crust"));
    parts.push(wrap(crust_chips));

    parts.push(heading("Toppings"));
    let all_toppings = toppings.get().unwrap_or_default();
    if pizza.is_specialty {
        let names: Vec<&str> = pizza.recipe_toppings.iter().map(|t| t.name.as_str()).collect();
        parts.push(note(&format!("Fixed recipe: {}. Specialty toppings cannot be changed.", names.join(", "))));
    } else {
        for category in s::ToppingCategory::ALL {
            let chips: Vec<Element> = all_toppings
                .iter()
                .filter(|t| t.category == *category)
                .map(|t| {
                    let topping = t.id;
                    let on = current.topping_ids.contains(&topping);
                    chip(format!("{} +{}", t.name, money(t.price_cents)), on, move || {
                        chosen.update(|ids| {
                            if let Some(at) = ids.iter().position(|x| *x == topping) {
                                ids.remove(at);
                            } else {
                                ids.push(topping);
                            }
                        })
                    })
                })
                .collect();
            let mut row = vec![rsx! { TextBlock { text: category.label(), width: 90.0, vertical_alignment: VerticalAlignment::Center } }];
            row.extend(chips);
            parts.push(wrap(row));
        }
    }

    let count = current.quantity;
    parts.push(heading("Quantity"));
    parts.push(
        stack(
            Orientation::Horizontal,
            8.0,
            vec![
                rsx! { Button { name: "Fewer", is_enabled: count > 1, on_click: move |_| quantity.update(|q| *q = (*q - 1).max(1)), "-" } },
                rsx! { TextBlock { name: "Quantity", text: count.to_string(), font_size: 16.0, vertical_alignment: VerticalAlignment::Center } },
                rsx! { Button { name: "More", is_enabled: count < 20, on_click: move |_| quantity.update(|q| *q = (*q + 1).min(20)), "+" } },
            ],
        )
        .into_element(),
    );

    match quote.get() {
        Some(Ok(q)) => parts.push(rsx! { TextBlock { name: "Quote", text: format!("{} each, {} for {count}", money(q.item_price_cents), money(q.line_total_cents)),
            font_size: 20.0, font_weight: FontWeight::SemiBold, margin: (0.0, 8.0, 0.0, 0.0) } }),
        Some(Err(message)) => parts.push(error_text(&message)),
        None => {}
    }
    if let Some(text) = message.get() {
        parts.push(error_text(&text));
    }

    let name = pizza.name.clone();
    let names: Vec<String> = if pizza.is_specialty {
        Vec::new()
    } else {
        current.topping_ids.iter().filter_map(|id| all_toppings.iter().find(|t| t.id == *id)).map(|t| t.name.clone()).collect()
    };
    let add = move || {
        let mut request = current.clone();
        request.quantity = session.with_untracked(|s| s.cart.merged_quantity(&request));
        match api().quote(&request) {
            Ok(quote) => {
                session.update(|s| s.cart.add(CartLine { request, pizza_name: name.clone(), topping_names: names.clone(), quote }));
                router.navigate("/cart");
            }
            Err(error) => message.set(Some(error)),
        }
    };
    parts.push(stack(
        Orientation::Horizontal,
        8.0,
        vec![
            rsx! { Button { name: "AddToCart", on_click: move |_| add(), "Add to cart" } },
            rsx! { Button { on_click: move |_| router.navigate("/menu"), "Back to menu" } },
        ],
    )
    .into_element());
    page(session, &pizza.name, stack(Orientation::Vertical, 4.0, parts).into_element())
}

// CartPage: lines with quantities, API prices, and the quoted subtotal.
#[component(rerender)]
fn CartPage(session: Signal<Session>) -> Element {
    let router = use_router();
    let message = use_signal(|| None::<String>);
    let lines = session.with(|s| s.cart.lines().to_vec());
    if lines.is_empty() {
        let body = stack(Orientation::Vertical, 8.0, vec![
            note("Your cart is empty."),
            rsx! { Button { on_click: move |_| router.navigate("/menu"), "Browse the menu" } },
        ]);
        return page(session, "Cart", body.into_element());
    }
    let requantify = move |index: usize, line: &CartLine, quantity: u32| {
        let mut request = line.request.clone();
        request.quantity = quantity;
        let (pizza_name, topping_names) = (line.pizza_name.clone(), line.topping_names.clone());
        move || match api().quote(&request) {
            Ok(quote) => session.update(|s| {
                s.cart.replace(index, CartLine { request: request.clone(), pizza_name: pizza_name.clone(), topping_names: topping_names.clone(), quote })
            }),
            Err(error) => message.set(Some(error)),
        }
    };
    let mut rows = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let quantity = line.request.quantity;
        let fewer = requantify(index, line, quantity.saturating_sub(1).max(1));
        let more = requantify(index, line, (quantity + 1).min(20));
        rows.push(rsx! {
            Grid { name: format!("Line-{index}"), column_definitions: [star(1.0), auto(), auto(), auto(), auto(), px(110.0), auto()], margin: (0.0, 0.0, 0.0, 6.0),
                TextBlock { text: line.summary(), text_wrapping: TextWrapping::Wrap, vertical_alignment: VerticalAlignment::Center }
                Button { Grid.column: 1, is_enabled: quantity > 1, on_click: move |_| fewer(), "-" }
                TextBlock { Grid.column: 2, text: quantity.to_string(), width: 30.0, vertical_alignment: VerticalAlignment::Center,
                    horizontal_alignment: HorizontalAlignment::Center }
                Button { Grid.column: 3, is_enabled: quantity < 20, on_click: move |_| more(), "+" }
                TextBlock { Grid.column: 4, text: format!("{} each", money(line.quote.item_price_cents)), margin: (12.0, 0.0, 0.0, 0.0), vertical_alignment: VerticalAlignment::Center }
                TextBlock { Grid.column: 5, text: money(line.quote.line_total_cents), font_weight: FontWeight::SemiBold,
                    horizontal_alignment: HorizontalAlignment::Right, vertical_alignment: VerticalAlignment::Center }
                Button { Grid.column: 6, margin: (12.0, 0.0, 0.0, 0.0), on_click: move |_| session.update(|s| s.cart.remove(index)), "Remove" }
            }
        });
    }
    let subtotal = session.with(|s| s.cart.quoted_subtotal());
    rows.push(rsx! { TextBlock { name: "Subtotal", text: format!("Subtotal {}", money(subtotal)), font_size: 18.0, font_weight: FontWeight::SemiBold,
        horizontal_alignment: HorizontalAlignment::Right } });
    if let Some(text) = message.get() {
        rows.push(error_text(&text));
    }
    rows.push(stack(Orientation::Horizontal, 8.0, vec![
        rsx! { Button { on_click: move |_| router.navigate("/menu"), "Add more pizzas" } },
        rsx! { Button { name: "Checkout", on_click: move |_| router.navigate("/checkout"), "Checkout" } },
    ]).into_element());
    page(session, "Cart", stack(Orientation::Vertical, 4.0, rows).into_element())
}

fn field(label: &str, value: Signal<String>, placeholder: &str) -> Element {
    rsx! {
        Grid { column_definitions: [px(130.0), star(1.0)], max_width: 520.0, horizontal_alignment: HorizontalAlignment::Left, margin: (0.0, 0.0, 0.0, 4.0),
            TextBlock { text: label.to_owned(), vertical_alignment: VerticalAlignment::Center }
            TextBox { name: label.replace(' ', ""), Grid.column: 1, text: value.two_way(), placeholder_text: placeholder.to_owned() }
        }
    }
}

// CheckoutPage: delivery address and payment, then PlaceOrder.
#[component(rerender)]
fn CheckoutPage(session: Signal<Session>) -> Element {
    let router = use_router();
    let name = use_signal(String::new);
    let email = use_signal(String::new);
    let phone = use_signal(String::new);
    let street = use_signal(String::new);
    let city = use_signal(String::new);
    let region = use_signal(String::new);
    let zip = use_signal(String::new);
    let payment = use_signal(|| String::from("tok_visa"));
    let message = use_signal(|| None::<String>);
    let busy = use_signal(|| false);

    let (empty, count, subtotal) = session.with(|s| (s.cart.is_empty(), s.cart.pizza_count(), s.cart.quoted_subtotal()));
    if empty {
        return page(session, "Checkout", note("Add a pizza to the cart before checking out."));
    }
    let submit = move || {
        let request = s::PlaceOrderRequest {
            name: name.get_untracked(),
            email: email.get_untracked(),
            phone: Some(phone.get_untracked()).filter(|p| !p.trim().is_empty()),
            address: s::AddressDto { street: street.get_untracked(), city: city.get_untracked(), state: region.get_untracked(), zip_code: zip.get_untracked() },
            items: session.with_untracked(|s| s.cart.requests()),
            payment_method: payment.get_untracked(),
        };
        busy.set(true);
        match api().place_order(&request) {
            Ok(order) => {
                session.update(|s| {
                    s.cart.clear();
                    s.last_order = Some(order.id);
                });
                router.navigate_and_reset(&format!("/orders/{}", order.id));
            }
            Err(error) => batch(|| {
                message.set(Some(error));
                busy.set(false);
            }),
        }
    };
    let mut parts = vec![
        note(&format!("{count} pizza(s), quoted subtotal {}. The API computes the charged total.", money(subtotal))),
        heading("Customer"),
        field("Name", name, "Ann Lee"),
        field("Email", email, "ann@example.com"),
        field("Phone", phone, "optional"),
        heading("Delivery address"),
        field("Street", street, "12 Elm St"),
        field("City", city, "Springfield"),
        field("State", region, "IL"),
        field("ZIP code", zip, "62701"),
        heading("Payment"),
        field("Card token", payment, "tok_visa"),
    ];
    if let Some(text) = message.get() {
        parts.push(error_text(&text));
    }
    parts.push(stack(Orientation::Horizontal, 8.0, vec![
        rsx! { Button { on_click: move |_| router.navigate("/cart"), "Back to cart" } },
        rsx! { Button { name: "PlaceOrder", is_enabled: !busy.get(), on_click: move |_| submit(), "Place order" } },
    ]).into_element());
    page(session, "Checkout", stack(Orientation::Vertical, 2.0, parts).into_element())
}

fn stage_strip(status: s::OrderStatus) -> Element {
    let (reached, total) = state::progress(status);
    let cells: Vec<Element> = TRACKED
        .iter()
        .enumerate()
        .map(|(at, stage)| {
            let done = at < reached;
            rsx! {
                Border { width: 120.0, padding: (6.0, 8.0), margin: (0.0, 0.0, 4.0, 0.0), corner_radius: 4.0,
                    background: if done { rgb(0x4C8C4A) } else { rgb(MUTED) },
                    TextBlock { text: stage.label(), foreground: if done { rgb(0xFFFFFF) } else { rgb(0x505050) },
                        horizontal_alignment: HorizontalAlignment::Center, font_weight: if at + 1 == reached { FontWeight::Bold } else { FontWeight::Normal } }
                }
            }
        })
        .collect();
    stack(Orientation::Vertical, 6.0, vec![
        wrap(cells),
        rsx! { ProgressBar { name: "Progress", minimum: 0.0, maximum: total as f64, value: reached as f64, width: 868.0, horizontal_alignment: HorizontalAlignment::Left } },
    ])
    .into_element()
}

fn order_lines(order: &s::OrderDto) -> Element {
    let mut rows: Vec<Element> = order
        .items
        .iter()
        .map(|item| {
            let toppings = if item.toppings.is_empty() { String::new() } else { format!(" with {}", item.toppings.join(", ")) };
            rsx! { TextBlock { text: format!("{} x {} {}, {} crust{toppings}: {}", item.quantity, item.size.label(), item.pizza_name, item.crust.label(), money(item.line_total_cents)),
                text_wrapping: TextWrapping::Wrap } }
        })
        .collect();
    rows.push(rsx! { TextBlock { name: "Total", text: format!("Total {}", money(order.total_cents)), font_size: 18.0, font_weight: FontWeight::SemiBold } });
    let a = &order.address;
    rows.push(note(&format!("Deliver to {}, {}, {} {}. Placed {}.", a.street, a.city, a.state, a.zip_code, order.created_at)));
    stack(Orientation::Vertical, 4.0, rows).into_element()
}

// OrderTrackingPage: the lifecycle stages with the current one marked.
#[component(rerender)]
fn OrderTrackingPage(session: Signal<Session>, id: u32) -> Element {
    let reload = use_signal(|| 0u32);
    let reason = use_signal(|| String::from("Changed my mind"));
    let message = use_signal(|| None::<String>);
    let order = use_memo(move || {
        reload.get();
        api().order(id)
    });
    let title = format!("Order #{id}");
    let order = match order.get() {
        Ok(order) => order,
        Err(error) => return page(session, &title, error_text(&error)),
    };
    let mut parts = vec![rsx! { TextBlock { name: "Status", text: format!("Status: {}", order.status.label()), font_size: 18.0 } }];
    if order.status == s::OrderStatus::Cancelled {
        parts.push(error_text(&format!("Cancelled: {}", order.cancellation_reason.clone().unwrap_or_default())));
    } else {
        parts.push(stage_strip(order.status));
    }
    parts.push(order_lines(&order));
    if let Some(text) = message.get() {
        parts.push(error_text(&text));
    }
    let mut actions = vec![rsx! { Button { name: "Refresh", on_click: move |_| reload.update(|n| *n += 1), "Refresh" } }];
    if state::can_cancel(order.status) {
        actions.push(rsx! { TextBox { name: "Reason", text: reason.two_way(), width: 240.0 } });
        actions.push(rsx! { Button { name: "Cancel", on_click: move |_| {
            match api().cancel_order(id, &reason.get_untracked()) {
                Ok(_) => reload.update(|n| *n += 1),
                Err(error) => message.set(Some(error)),
            }
        }, "Cancel order" } });
    }
    parts.push(stack(Orientation::Horizontal, 8.0, actions).into_element());
    page(session, &title, stack(Orientation::Vertical, 8.0, parts).into_element())
}

fn admin_only(session: Signal<Session>, title: &str) -> Option<Element> {
    if session.with(|s| s.admin) {
        None
    } else {
        Some(page(session, title, note("Turn on Admin mode to see this page.")))
    }
}

fn bar_chart(volume: &[s::DailyCountDto]) -> Element {
    const HEIGHT: f64 = 160.0;
    let bars = state::bars(volume, HEIGHT);
    let width = (860.0 / bars.len().max(1) as f64).clamp(6.0, 48.0);
    let columns: Vec<Element> = bars
        .iter()
        .map(|bar| {
            rsx! {
                StackPanel { width: width, vertical_alignment: VerticalAlignment::Bottom,
                    TextBlock { text: if bar.count > 0 { bar.count.to_string() } else { String::new() }, font_size: 10.0,
                        horizontal_alignment: HorizontalAlignment::Center }
                    Border { height: bar.height.max(1.0), margin: (1.0, 0.0), background: rgb(0x3A6EA5) }
                }
            }
        })
        .collect();
    let first = volume.first().map(|d| d.date.clone()).unwrap_or_default();
    let last = volume.last().map(|d| d.date.clone()).unwrap_or_default();
    let total: u32 = volume.iter().map(|d| d.count).sum();
    stack(Orientation::Vertical, 4.0, vec![
        stack(Orientation::Horizontal, 0.0, columns).height(HEIGHT + 16.0).into_element(),
        note(&format!("{first} to {last}: {total} orders")),
    ])
    .into_element()
}

fn pie_chart(revenue: &[s::RevenueSliceDto]) -> Element {
    let slices = state::slices(revenue);
    if slices.is_empty() {
        return note("No revenue in this range.");
    }
    let (cx, cy, r) = (110.0, 110.0, 100.0);
    let shapes: Vec<Element> = slices
        .iter()
        .enumerate()
        .map(|(at, slice)| {
            let color = rgb(PALETTE[at % PALETTE.len()]);
            if slice.sweep >= 2.0 * PI - 1e-6 {
                return rsx! { Ellipse { width: 2.0 * r, height: 2.0 * r, Canvas.left: cx - r, Canvas.top: cy - r, fill: color } };
            }
            let (x0, y0) = state::on_circle(cx, cy, r, slice.start);
            let (x1, y1) = state::on_circle(cx, cy, r, slice.start + slice.sweep);
            let data = path_data().move_to(cx, cy).line_to(x0, y0).arc_to(r, r, 0.0, slice.sweep > PI, SweepDirection::Clockwise, x1, y1).close();
            rsx! { Path { data: data, fill: color, stroke: rgb(0xFFFFFF), stroke_thickness: 1.0 } }
        })
        .collect();
    let legend: Vec<Element> = slices
        .iter()
        .enumerate()
        .map(|(at, slice)| {
            rsx! {
                StackPanel { orientation: Orientation::Horizontal, spacing: 8.0,
                    Border { width: 14.0, height: 14.0, background: rgb(PALETTE[at % PALETTE.len()]), vertical_alignment: VerticalAlignment::Center }
                    TextBlock { text: format!("{}: {} ({:.0}%)", slice.label, money(slice.cents), slice.share * 100.0) }
                }
            }
        })
        .collect();
    let pie = canvas().width(2.0 * cx).height(2.0 * cy).children(shapes).into_element();
    stack(Orientation::Horizontal, 24.0, vec![pie, stack(Orientation::Vertical, 6.0, legend).vertical_alignment(VerticalAlignment::Center).into_element()])
        .into_element()
}

// AdminDashboardPage: OrderVolumeChart and RevenueBreakdownChart over the
// startDate and endDate sliders, plus the simulated PayGate mode.
#[component(rerender)]
fn AdminDashboardPage(session: Signal<Session>) -> Element {
    let today = use_hook(state::today);
    let start = use_signal(|| (WINDOW_DAYS - 13) as f64);
    let end = use_signal(|| WINDOW_DAYS as f64);
    let mode = use_signal(|| admin_api().paygate());
    let data = use_memo(move || {
        let (from, to) = state::date_range(today, start.get(), end.get())?;
        let api = admin_api();
        Ok::<_, String>((api.volume(&from, &to)?, api.revenue(&from, &to)?))
    });
    if let Some(blocked) = admin_only(session, "Dashboard") {
        return blocked;
    }
    let slider_row = |label: &str, value: Signal<f64>, name: &str| {
        let day = state::format_day(state::slider_day(today, value.get()));
        rsx! {
            Grid { column_definitions: [px(90.0), px(420.0), auto()],
                TextBlock { text: label.to_owned(), vertical_alignment: VerticalAlignment::Center }
                Slider { name: name.to_owned(), Grid.column: 1, minimum: 0.0, maximum: WINDOW_DAYS as f64, tick_frequency: 1.0,
                    is_snap_to_tick_enabled: true, value: value.two_way() }
                TextBlock { Grid.column: 2, text: day, margin: (12.0, 0.0, 0.0, 0.0), vertical_alignment: VerticalAlignment::Center }
            }
        }
    };
    let mut parts = vec![slider_row("Start date", start, "StartDate"), slider_row("End date", end, "EndDate")];
    match data.get() {
        Ok((volume, revenue)) => {
            parts.push(heading("Order volume"));
            parts.push(bar_chart(&volume));
            parts.push(heading("Revenue by pizza"));
            parts.push(pie_chart(&revenue));
        }
        Err(error) => parts.push(error_text(&error)),
    }
    parts.push(heading("Payment gateway (simulated PayGate)"));
    match mode.get() {
        Ok(current) => parts.push(wrap(
            s::PayGateMode::ALL
                .iter()
                .map(|&option| chip(option.label().into(), current == option, move || mode.set(admin_api().set_paygate(option))))
                .collect(),
        )),
        Err(error) => parts.push(error_text(&error)),
    }
    page(session, "Dashboard", stack(Orientation::Vertical, 6.0, parts).into_element())
}

// AdminOrdersPage: every order, filtered by status, with advance and cancel.
#[component(rerender)]
fn AdminOrdersPage(session: Signal<Session>) -> Element {
    let router = use_router();
    let status = use_signal(|| None::<s::OrderStatus>);
    let reload = use_signal(|| 0u32);
    let message = use_signal(|| None::<String>);
    let orders = use_memo(move || {
        reload.get();
        admin_api().admin_orders(status.get())
    });
    if let Some(blocked) = admin_only(session, "All orders") {
        return blocked;
    }
    let act = move |result: Result<s::OrderDto, String>| match result {
        Ok(_) => batch(|| {
            message.set(None);
            reload.update(|n| *n += 1);
        }),
        Err(error) => message.set(Some(error)),
    };
    let mut parts = vec![filter_row("Status", s::OrderStatus::ALL, status, s::OrderStatus::label)];
    if let Some(text) = message.get() {
        parts.push(error_text(&text));
    }
    match orders.get() {
        Err(error) => parts.push(error_text(&error)),
        Ok(orders) if orders.is_empty() => parts.push(note("No orders.")),
        Ok(orders) => {
            for order in orders {
                let id = order.id;
                let pizzas: Vec<String> = order.items.iter().map(|i| format!("{} x {}", i.quantity, i.pizza_name)).collect();
                let mut actions = vec![rsx! { Button { on_click: move |_| router.navigate(&format!("/orders/{id}")), "View" } }];
                if state::can_advance(order.status) {
                    actions.push(rsx! { Button { name: format!("Advance-{id}"), on_click: move |_| act(admin_api().advance_order(id)), "Advance" } });
                }
                if state::can_cancel(order.status) {
                    actions.push(rsx! { Button { name: format!("Cancel-{id}"), on_click: move |_| act(admin_api().cancel_order(id, "Cancelled by staff")), "Cancel" } });
                }
                parts.push(rsx! {
                    Grid { name: format!("Order-{id}"), column_definitions: [px(60.0), px(170.0), star(1.0), px(90.0), px(130.0), px(220.0)], margin: (0.0, 0.0, 0.0, 4.0),
                        TextBlock { text: format!("#{id}"), font_weight: FontWeight::SemiBold, vertical_alignment: VerticalAlignment::Center }
                        TextBlock { Grid.column: 1, text: order.created_at.replace('T', " ").trim_end_matches('Z').to_owned(), vertical_alignment: VerticalAlignment::Center }
                        TextBlock { Grid.column: 2, text: pizzas.join(", "), text_wrapping: TextWrapping::Wrap, vertical_alignment: VerticalAlignment::Center }
                        TextBlock { Grid.column: 3, text: money(order.total_cents), vertical_alignment: VerticalAlignment::Center }
                        TextBlock { Grid.column: 4, text: order.status.label(), vertical_alignment: VerticalAlignment::Center }
                        {stack(Orientation::Horizontal, 6.0, actions).grid_column(5).into_element()}
                    }
                });
            }
        }
    }
    page(session, "All orders", stack(Orientation::Vertical, 4.0, parts).into_element())
}
