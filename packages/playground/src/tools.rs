use aomi_sdk::{Ctx, Outcome, Result, Tool, err};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use crate::BUILD;

#[derive(Deserialize, JsonSchema)]
pub struct GreetArgs {
    /// Who to greet.
    name: String,
    /// Add an exclamation mark. Defaults to false.
    #[serde(default)]
    excited: bool,
}

pub struct Greet;

impl Tool for Greet {
    const NAME: &'static str = "greet";
    const DESCRIPTION: &'static str = "Greet someone by name, optionally with excitement.";
    type Args = GreetArgs;

    async fn run(args: GreetArgs, _ctx: &Ctx) -> Result<Outcome> {
        let name = args.name.trim();
        if name.is_empty() {
            return Err(err("empty_name", "name is empty"));
        }
        let punct = if args.excited { "!" } else { "." };
        Ok(Outcome::data(
            json!({ "greeting": format!("Hello, {name}{punct}") }),
        ))
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct AboutArgs {}

pub struct About;

impl Tool for About {
    const NAME: &'static str = "about";
    const DESCRIPTION: &'static str = "Report which build of this package is running: package name, build, \
         package world version, and the chat thread id.";
    type Args = AboutArgs;

    async fn run(_args: AboutArgs, ctx: &Ctx) -> Result<Outcome> {
        Ok(Outcome::data(json!({
            "package": "playground",
            "build": BUILD,
            "world": aomi_sdk::WORLD,
            "thread_id": ctx.thread_id,
        })))
    }
}
