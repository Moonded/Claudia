use ::serenity::all::prelude::GatewayIntents;
use ::serenity::model::id::ChannelId;
use poise::serenity_prelude as serenity;
use sqlx::PgPool;
use std::collections::HashSet;
use std::{env, path::Path, process};

mod commands;
mod data;
mod db;
mod events;
pub mod logger;

pub struct Data {
    pub db: PgPool,
}
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;
pub type Framework<'a> = poise::FrameworkContext<'a, Data, Error>;

async fn event_handler(framework: Framework<'_>, event: &serenity::FullEvent) -> Result<(), Error> {
    let ctx = &framework.serenity_context;

    // Give us a console info whenever the bot is ready.
    events::ready::ready(ctx, event).await?;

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
    let database_url: String = env::var("DATABASE_URL").expect("Missing DATABASE_URL");

    // Connect and migrate before going anywhere near Discord, so a bad database fails fast.
    let pool = match db::connect(&database_url).await {
        Ok(pool) => {
            log!("Connected to the database and applied migrations.");
            pool
        }
        Err(e) => {
            error!("Failed to set up the database: {}", e);
            process::exit(1);
        }
    };
    let setup_pool = pool.clone();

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
                commands::context::reaction::coin_flip::coin_flip(),
                commands::slash::request::request_access(),
                commands::slash::access::grant_access(),
                commands::slash::shutdown::shutdown(),
                commands::slash::stats::stats(),
            ],
            event_handler: move |framework, event| Box::pin(event_handler(framework, event)),
            owners: HashSet::from([serenity::UserId::new(220278978898821121)]),
            initialize_owners: false,
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_in_guild(
                    ctx,
                    &framework.options().commands,
                    serenity::GuildId::new(1278051511087399114),
                )
                .await?;
                Ok(Data { db: setup_pool })
            })
        })
        .build();

    let intents = GatewayIntents::DIRECT_MESSAGES;

    let mut client = serenity::ClientBuilder::new(token, intents)
        .status(serenity::OnlineStatus::Offline)
        .framework(framework)
        .await?;

    let shard_manager = client.shard_manager.clone();
    let http = client.http.clone();

    tokio::spawn(async move {
        wait_for_signal().await;

        let id: u64 = env::var("LOG")
            .expect("Missing LOG")
            .parse::<u64>()
            .expect("Failed to parse number");

        let log_channel = ChannelId::new(id);

        if let Err(e) = log_channel.say(http, "Shutting down...").await {
            error!("Failed to send shutdown message: {}", e);
        }

        shard_manager.shutdown_all().await;
    });

    client.start_autosharded().await?;

    pool.close().await;

    log!("Bot shut down cleanly.");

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
