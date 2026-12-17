//! `pizzashop-client`. The API address comes from `PIZZASHOP_API` (default
//! `http://localhost:5100`); `PIZZASHOP_START` picks the first route, and a
//! route under `/admin` starts in Admin mode.

use ferroui_view::prelude::*;
use pizzashop_client::state::Session;
use pizzashop_client::{app, capture_if_asked};

fn main() {
    let start = std::env::var("PIZZASHOP_START").unwrap_or_else(|_| "/menu".into());
    let admin = start.starts_with("/admin");
    launch_with(
        move || {
            let session = signal(Session { admin, ..Session::default() });
            window().title("PizzaShop").width(1100.0).height(820.0).child(app().session(Some(session)).path(start.clone())).into_element()
        },
        capture_if_asked,
    );
}
