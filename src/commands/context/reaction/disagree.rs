use crate::{Context, Error, data, db, error, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

#[poise::command(
    context_menu_command = "Dissagreeing",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150,
    guild_only
)]
pub async fn disagree(
    ctx: Context<'_>,
    #[description = "To dissagree to a message"] message: serenity::Message,
) -> Result<(), Error> {
    if message.author.bot {
        return Ok(());
    }

    // Defer so Discord doesn't time out while we react and reply
    ctx.defer_ephemeral().await?;

    let messages = data::dissagre::MESSAGES;

    let line = *messages
        .choose(&mut rand::rng())
        .expect("MESSAGES is not empty");

    message.reply_ping(ctx, line).await?;

    let Some(guild_id) = ctx.guild_id() else {
        ctx.say("This only works in a server.").await?;
        return Ok(());
    };

    ctx.say("Done.").await?;

    if let Err(e) = db::record(
        &ctx.data().db,
        db::Stat::Disagree,
        guild_id.get(),
        ctx.author().id.get(),
    )
    .await
    {
        error!("Failed to record agree stat: {}", e);
    }

    let channel_name = message
        .guild_id
        .and_then(|guild_id| ctx.cache().guild(guild_id))
        .and_then(|guild| {
            guild
                .channels
                .get(&message.channel_id)
                .map(|channel| channel.name.clone())
        })
        .unwrap_or_else(|| "Unknown".to_string());

    let guild_name = ctx
        .guild()
        .map(|guild| guild.name.clone())
        .unwrap_or_else(|| "Unknown".to_string());

    log!(
        "Disagree: user {} on message {} in {}, guild: {:?}",
        ctx.author().name,
        message.channel_id,
        channel_name,
        guild_name
    );

    Ok(())
}
