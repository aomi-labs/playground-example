//! The Space Café: `menu_search` and `order_total` over a fixed menu.

use std::collections::HashMap;

use aomi_sdk::{Ctx, Outcome, Result, Tool, err};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Item {
    id: String,
    name: String,
    price_cents: u32,
    tags: Vec<String>,
}

fn menu() -> Vec<Item> {
    serde_json::from_str(include_str!("menu.json")).expect("menu.json is valid")
}

#[derive(Deserialize, JsonSchema)]
pub struct MenuSearchArgs {
    /// Text to match against item names and tags, e.g. "coffee" or "mochi".
    query: String,
    /// Maximum items to return, 1 to 10. Defaults to 3.
    limit: Option<u32>,
}

pub struct MenuSearch;

impl Tool for MenuSearch {
    const NAME: &'static str = "menu_search";
    const DESCRIPTION: &'static str = "Search the Space Café menu by name or tag. Returns items with id, name, price_cents and tags.";
    type Args = MenuSearchArgs;

    async fn run(args: MenuSearchArgs, _ctx: &Ctx) -> Result<Outcome> {
        let limit = args.limit.unwrap_or(3);
        if !(1..=10).contains(&limit) {
            return Err(err("invalid_limit", "limit must be 1–10"));
        }
        let query = args.query.trim().to_lowercase();
        let mut items = menu()
            .into_iter()
            .filter(|item| {
                item.name.to_lowercase().contains(&query)
                    || item
                        .tags
                        .iter()
                        .any(|tag| tag.to_lowercase().contains(&query))
            })
            .collect::<Vec<_>>();
        items.sort_by(|a, b| a.id.cmp(&b.id));
        let items = items
            .into_iter()
            .take(limit as usize)
            .map(|item| {
                json!({
                    "id": item.id,
                    "name": item.name,
                    "price_cents": item.price_cents,
                    "tags": item.tags,
                })
            })
            .collect::<Vec<_>>();
        Ok(Outcome::data(json!({ "items": items })))
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct OrderLine {
    /// Menu item id exactly as returned by menu_search, e.g. "C-01".
    id: String,
    /// Quantity, 1 to 20 per item. Lines with the same id count together.
    qty: u32,
}

#[derive(Deserialize, JsonSchema)]
pub struct OrderTotalArgs {
    /// Items to order.
    items: Vec<OrderLine>,
}

pub struct OrderTotal;

impl Tool for OrderTotal {
    const NAME: &'static str = "order_total";
    const DESCRIPTION: &'static str = "Price an order of Space Café items. Returns per-line subtotals and the total, all in cents.";
    type Args = OrderTotalArgs;

    async fn run(args: OrderTotalArgs, _ctx: &Ctx) -> Result<Outcome> {
        let menu = menu();
        let mut total_cents = 0;
        let mut lines = Vec::with_capacity(args.items.len());
        let mut qty_by_id = HashMap::new();
        for line in args.items {
            let item = menu
                .iter()
                .find(|item| item.id == line.id)
                .ok_or_else(|| err("unknown_id", format!("{} is not on the menu", line.id)))?;
            // Lines with the same id count together, so an order can't dodge the
            // limit by splitting one item across several lines.
            let ordered = qty_by_id.entry(item.id.as_str()).or_insert(0);
            *ordered += line.qty;
            if line.qty == 0 || *ordered > 20 {
                return Err(err("invalid_qty", "qty must be 1–20 per item"));
            }
            let subtotal_cents = item.price_cents * line.qty;
            total_cents += subtotal_cents;
            lines.push(json!({
                "id": item.id,
                "name": item.name,
                "qty": line.qty,
                "subtotal_cents": subtotal_cents,
            }));
        }
        Ok(Outcome::data(
            json!({ "lines": lines, "total_cents": total_cents }),
        ))
    }
}
