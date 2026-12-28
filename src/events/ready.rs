use crate::{Error, log};
use ::serenity::model::id::ChannelId;
use poise::serenity_prelude as serenity;
use serenity::gateway::ActivityData;

use std::env;

pub async fn ready(ctx: &serenity::Context, event: &serenity::FullEvent) -> Result<(), Error> {
    if let serenity::FullEvent::Ready { data_about_bot } = event {
        log!(
            "Logged into {}. Running on {} server(s).",
            data_about_bot.user.name,
            data_about_bot.guilds.len()
        );

        let id: u64 = env::var("LOG")
            .expect("Missing LOG")
            .parse::<u64>()
            .expect("Failed to parse number");

        let log_channel = ChannelId::new(id);

        log_channel.say(ctx, "I am back...").await?;

        ctx.shard
            .set_activity(Some(ActivityData::custom("Build your own project.")));

        if let Some(shard_info) = data_about_bot.shard {
            log!("Running on {} shard(s).", shard_info.total);
        }
    }

    Ok(())
}
