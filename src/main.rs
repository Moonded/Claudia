use ::serenity::all::prelude::GatewayIntents;
use poise::serenity_prelude as serenity;
use std::collections::HashSet;
use std::{env, path::Path, process};

mod commands;
mod data;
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
                commands::context::emojis::thumbs_down::thumbs_down(),
                commands::context::emojis::thumbs_up::thumbs_up(),
                commands::context::emojis::eyes::eyes(),
                commands::context::reaction::project::project(),
                commands::context::reaction::summon::calling(),
                commands::context::reaction::disagree::disagree(),
                commands::context::reaction::agree::agree(),
                commands::context::reaction::name::name(),
                commands::context::reaction::refuse::refuse(),
                commands::slash::request::request_access(),
                commands::slash::access::grant_access(),
                commands::slash::shutdown::shutdown(),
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

    let intents = GatewayIntents::DIRECT_MESSAGES;

    let mut client = serenity::ClientBuilder::new(token, intents)
        .status(serenity::OnlineStatus::Offline)
        .framework(framework)
        .await?;

    let shard_manager = client.shard_manager.clone();
    tokio::spawn(async move {
        wait_for_signal().await;
        shard_manager.shutdown_all().await;
    });

    client.start().await?;
    println!("Bot shut down cleanly.");

    Ok(())
}

async fn wait_for_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate()).expect("SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}
