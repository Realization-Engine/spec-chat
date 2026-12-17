//! Client state that needs no window: the cart, the session, date ranges
//! for the dashboard sliders, and chart geometry. Prices come only from API
//! quotes (RustServerAuthoritativePricing); the client formats them.

use pizzashop_shared as s;
use std::f64::consts::PI;

pub fn money(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}${}.{:02}", cents.abs() / 100, cents.abs() % 100)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CartLine {
    pub request: s::ItemRequestDto,
    pub pizza_name: String,
    pub topping_names: Vec<String>,
    pub quote: s::QuoteDto,
}

impl CartLine {
    pub fn summary(&self) -> String {
        let mut text = format!("{} {}, {} crust", self.request.size.label(), self.pizza_name, self.request.crust.label());
        if !self.topping_names.is_empty() {
            text.push_str(&format!(" with {}", self.topping_names.join(", ")));
        }
        text
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cart {
    lines: Vec<CartLine>,
}

impl Cart {
    pub fn lines(&self) -> &[CartLine] {
        &self.lines
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn pizza_count(&self) -> u32 {
        self.lines.iter().map(|line| line.request.quantity).sum()
    }

    /// Identical requests merge into one line; the caller supplies the quote
    /// for the merged quantity.
    pub fn add(&mut self, line: CartLine) {
        let same = |existing: &CartLine| {
            let (a, b) = (&existing.request, &line.request);
            (a.pizza_id, a.size, a.crust, &a.topping_ids) == (b.pizza_id, b.size, b.crust, &b.topping_ids)
        };
        match self.lines.iter_mut().find(|existing| same(existing)) {
            Some(existing) => *existing = line,
            None => self.lines.push(line),
        }
    }

    /// The quantity a new line would have after merging with an equal line.
    pub fn merged_quantity(&self, request: &s::ItemRequestDto) -> u32 {
        self.lines
            .iter()
            .find(|l| (l.request.pizza_id, l.request.size, l.request.crust, &l.request.topping_ids) == (request.pizza_id, request.size, request.crust, &request.topping_ids))
            .map_or(0, |l| l.request.quantity)
            + request.quantity
    }

    pub fn replace(&mut self, index: usize, line: CartLine) {
        if let Some(slot) = self.lines.get_mut(index) {
            *slot = line;
        }
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.lines.len() {
            self.lines.remove(index);
        }
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }

    /// The sum of the API's line totals. The charged total is the one the
    /// API returns with the placed order.
    pub fn quoted_subtotal(&self) -> i64 {
        self.lines.iter().map(|line| line.quote.line_total_cents).sum()
    }

    pub fn requests(&self) -> Vec<s::ItemRequestDto> {
        self.lines.iter().map(|line| line.request.clone()).collect()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    pub cart: Cart,
    pub admin: bool,
    pub last_order: Option<u32>,
}

/// The lifecycle stages the tracking page draws, and how far an order is.
pub fn progress(status: s::OrderStatus) -> (usize, usize) {
    let stages = TRACKED.len();
    let reached = TRACKED.iter().position(|stage| *stage == status).map_or(0, |at| at + 1);
    (reached, stages)
}

pub const TRACKED: [s::OrderStatus; 7] = [
    s::OrderStatus::Pending,
    s::OrderStatus::Confirmed,
    s::OrderStatus::Preparing,
    s::OrderStatus::Baking,
    s::OrderStatus::Ready,
    s::OrderStatus::OutForDelivery,
    s::OrderStatus::Delivered,
];

pub fn can_cancel(status: s::OrderStatus) -> bool {
    matches!(status, s::OrderStatus::Pending | s::OrderStatus::Confirmed)
}

pub fn can_advance(status: s::OrderStatus) -> bool {
    TRACKED.iter().position(|stage| *stage == status).is_some_and(|at| at > 0 && at + 1 < TRACKED.len())
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let month = i64::from(month);
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn format_day(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn today() -> i64 {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    seconds.div_euclid(86_400)
}

/// The dashboard sliders select whole days in a window ending today.
pub const WINDOW_DAYS: i64 = 60;

pub fn slider_day(today: i64, value: f64) -> i64 {
    today - WINDOW_DAYS + value.round().clamp(0.0, WINDOW_DAYS as f64) as i64
}

pub fn date_range(today: i64, start: f64, end: f64) -> Result<(String, String), String> {
    let (from, to) = (slider_day(today, start), slider_day(today, end));
    if to < from {
        return Err("The end date is before the start date.".into());
    }
    Ok((format_day(from), format_day(to)))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub label: String,
    pub count: u32,
    pub height: f64,
}

/// Bar heights scaled so the busiest day fills `max_height`.
pub fn bars(volume: &[s::DailyCountDto], max_height: f64) -> Vec<Bar> {
    let peak = volume.iter().map(|day| day.count).max().unwrap_or(0).max(1);
    volume
        .iter()
        .map(|day| Bar { label: day.date[5..].to_owned(), count: day.count, height: max_height * f64::from(day.count) / f64::from(peak) })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slice {
    pub label: String,
    pub cents: i64,
    pub share: f64,
    /// Angles in radians, clockwise from twelve o'clock.
    pub start: f64,
    pub sweep: f64,
}

pub fn slices(revenue: &[s::RevenueSliceDto]) -> Vec<Slice> {
    let total: i64 = revenue.iter().map(|slice| slice.revenue_cents).sum();
    if total <= 0 {
        return Vec::new();
    }
    let mut start = 0.0;
    revenue
        .iter()
        .map(|slice| {
            let share = slice.revenue_cents as f64 / total as f64;
            let result = Slice { label: slice.pizza_name.clone(), cents: slice.revenue_cents, share, start, sweep: share * 2.0 * PI };
            start += result.sweep;
            result
        })
        .collect()
}

/// A point on the circle of `radius` around `(cx, cy)` at `angle`.
pub fn on_circle(cx: f64, cy: f64, radius: f64, angle: f64) -> (f64, f64) {
    (cx + radius * angle.sin(), cy - radius * angle.cos())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(pizza_id: u32, quantity: u32, total: i64) -> CartLine {
        CartLine {
            request: s::ItemRequestDto { pizza_id, size: s::PizzaSize::Large, crust: s::CrustType::Thin, topping_ids: vec![1], quantity },
            pizza_name: "Margherita".into(),
            topping_names: vec!["Pepperoni".into()],
            quote: s::QuoteDto { item_price_cents: total / i64::from(quantity), line_total_cents: total },
        }
    }

    #[test]
    fn cart_merges_equal_lines_and_sums_quotes() {
        let mut cart = Cart::default();
        cart.add(line(3, 1, 1624));
        assert_eq!(cart.merged_quantity(&line(3, 2, 0).request), 3);
        cart.add(line(3, 3, 4872));
        cart.add(line(4, 1, 1749));
        assert_eq!((cart.lines().len(), cart.pizza_count(), cart.quoted_subtotal()), (2, 4, 4872 + 1749));
        cart.remove(0);
        assert_eq!(cart.lines()[0].request.pizza_id, 4);
        assert_eq!(cart.lines()[0].summary(), "Large 14\" Margherita, Thin crust with Pepperoni");
    }

    #[test]
    fn money_and_progress() {
        assert_eq!(money(3492), "$34.92");
        assert_eq!(money(5), "$0.05");
        assert_eq!(progress(s::OrderStatus::Baking), (4, 7));
        assert_eq!(progress(s::OrderStatus::Cancelled), (0, 7));
        assert!(can_cancel(s::OrderStatus::Confirmed) && !can_cancel(s::OrderStatus::Baking));
        assert!(can_advance(s::OrderStatus::Confirmed) && !can_advance(s::OrderStatus::Pending));
        assert!(!can_advance(s::OrderStatus::Delivered));
    }

    #[test]
    fn slider_dates_round_trip_and_reject_reversed_ranges() {
        let today = days_from_civil(2026, 3, 1);
        assert_eq!(format_day(today), "2026-03-01");
        assert_eq!(date_range(today, 53.0, 60.0).unwrap(), ("2026-02-22".into(), "2026-03-01".into()));
        assert!(date_range(today, 10.0, 9.0).is_err());
        assert_eq!(slider_day(today, 99.0), today);
    }

    #[test]
    fn chart_geometry() {
        let volume = vec![
            s::DailyCountDto { date: "2026-03-01".into(), count: 2 },
            s::DailyCountDto { date: "2026-03-02".into(), count: 4 },
        ];
        let bars = bars(&volume, 100.0);
        assert_eq!((bars[0].label.as_str(), bars[0].height, bars[1].height), ("03-01", 50.0, 100.0));

        let revenue = vec![
            s::RevenueSliceDto { pizza_name: "A".into(), revenue_cents: 300 },
            s::RevenueSliceDto { pizza_name: "B".into(), revenue_cents: 100 },
        ];
        let slices = slices(&revenue);
        assert!((slices[0].share - 0.75).abs() < 1e-9 && (slices[1].start - 1.5 * PI).abs() < 1e-9);
        let (x, y) = on_circle(50.0, 50.0, 10.0, PI / 2.0);
        assert!((x - 60.0).abs() < 1e-9 && (y - 50.0).abs() < 1e-9);
        assert!(super::slices(&[]).is_empty());
    }
}
