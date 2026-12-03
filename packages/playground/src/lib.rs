//! Aomi Playground: a starter package you can fork, edit and publish.
//!
//! `greet` and `about` are in `src/tools.rs`; `menu_search` and `order_total`
//! are in `src/cafe.rs`. Add a tool by writing a `Tool` impl and listing it in
//! `package!` below, then add a fixture for it under `fixtures/`.

mod cafe;
mod tools;

pub use cafe::{MenuSearch, OrderTotal};
pub use tools::{About, Greet};

/// Bump this when you ship a change so `about` shows which build is running.
pub const BUILD: &str = "v1";

aomi_sdk::package!(Greet, About, MenuSearch, OrderTotal);

#[cfg(test)]
mod tests {
    // Each file in fixtures/ is one tool call and its exact result. The same
    // files run on the compiled component in the real sandbox under
    // `aomi build test`.
    #[test]
    fn fixtures() {
        aomi_sdk::testing::run_fixtures!("fixtures");
    }
}
