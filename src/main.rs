use ::serenity::all::prelude::GatewayIntents;
use poise::serenity_prelude as serenity;
use std::collections::HashSet;
use std::{env, path::Path, process};

mod commands;
mod events;
pub mod logger;

pub struct Data {}
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;
pub type Framework<'a> = poise::FrameworkContext<'a, Data, Error>;

async fn event_handler(
    _framework: Framework<'_>,
    event: &serenity::FullEvent,
) -> Result<(), Error> {
    // Give us a console info whenever the bot is ready.
    events::ready::ready(event)?;

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let args: Vec<String> = env::args().collect();

    let env_path = match args.len() {
        1 => ".env",
        3 if args[1] == "--env" => &args[2],
        _ => {
            error!("Usage: <bot> [--env <path-to-env-file>]");
            process::exit(1);
        }
    };

    let path = Path::new(env_path);

    if !path.exists() {
        error!("Environment file not found: {}", path.display());
        process::exit(1);
    }

    dotenv::from_path(path).unwrap_or_else(|e| {
        error!("Failed to load environment file: {}", e);
        process::exit(1);
    });

    let token: String = env::var("DISCORD_TOKEN").expect("Missing DISCORD_TOKEN");

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![
                commands::context::down::thumbs_down(),
                commands::context::react_eyes::eyes(),
                commands::context::up::thumbs_up(),
                commands::context::project::project(),
                commands::context::summon::calling(),
                commands::context::disagree::disagree(),
                commands::context::agree::agree(),
                commands::request::request_access(),
                commands::access::grant_access(),
            ],
            event_handler: move |framework, event| Box::pin(event_handler(framework, event)),
            owners: HashSet::from([serenity::UserId::new(220278978898821121)]),
            initialize_owners: false,
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data {})
            })
        })
        .build();

    let client = serenity::ClientBuilder::new(token, GatewayIntents::DIRECT_MESSAGES)
        .status(serenity::OnlineStatus::Offline)
        .framework(framework)
        .await;
    client.unwrap().start().await.unwrap();

    Ok(())
}
