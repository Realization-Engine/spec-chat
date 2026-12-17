//! Aggregations behind OrderVolumeChart and RevenueBreakdownChart.
//! Cancelled orders are excluded; dates are the UTC date of `created_at`.

use crate::dates::{format_date, parse_date};
use crate::model::{Money, Order, OrderStatus};
use crate::DomainError;
use std::collections::BTreeMap;

pub struct DateRange {
    pub from: i64,
    pub to: i64,
}

impl DateRange {
    /// At most 366 days, so a request cannot ask for an unbounded series.
    pub fn parse(from: &str, to: &str) -> Result<Self, DomainError> {
        let bad = || DomainError::Validation("Dates must be YYYY-MM-DD.".into());
        let range = DateRange { from: parse_date(from).ok_or_else(bad)?, to: parse_date(to).ok_or_else(bad)? };
        if range.to < range.from {
            return Err(DomainError::Validation("The end date is before the start date.".into()));
        }
        if range.to - range.from > 365 {
            return Err(DomainError::Validation("A range covers at most 366 days.".into()));
        }
        Ok(range)
    }

    fn contains(&self, order: &Order) -> bool {
        parse_date(&order.created_at).is_some_and(|day| (self.from..=self.to).contains(&day))
    }
}

fn counted(order: &Order) -> bool {
    order.status != OrderStatus::Cancelled
}

/// One entry per day of the range, zero-filled.
pub fn volume_by_date(orders: &[Order], range: &DateRange) -> Vec<(String, u32)> {
    let mut counts: BTreeMap<i64, u32> = (range.from..=range.to).map(|day| (day, 0)).collect();
    for order in orders.iter().filter(|o| counted(o) && range.contains(o)) {
        if let Some(day) = parse_date(&order.created_at) {
            *counts.entry(day).or_default() += 1;
        }
    }
    counts.into_iter().map(|(day, count)| (format_date(day), count)).collect()
}

/// Revenue per pizza name, largest first, ties by name.
pub fn revenue_by_pizza(orders: &[Order], range: &DateRange) -> Vec<(String, Money)> {
    let mut totals: BTreeMap<String, Money> = BTreeMap::new();
    for order in orders.iter().filter(|o| counted(o) && range.contains(o)) {
        for item in &order.items {
            let total = totals.entry(item.pizza_name.clone()).or_default();
            *total = *total + item.line_total();
        }
    }
    let mut slices: Vec<_> = totals.into_iter().collect();
    slices.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    slices
}
