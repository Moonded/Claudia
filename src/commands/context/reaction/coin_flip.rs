use crate::{Context, Error, data, db, error, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

#[poise::command(
    context_menu_command = "Coin Flip",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150,
    guild_only
)]
pub async fn coin_flip(
    ctx: Context<'_>,
    #[description = "Flip a coin on a message."] message: serenity::Message,
) -> Result<(), Error> {
    if message.author.bot {
        ctx.say("I don't flip coins for bots.").await?;
        return Ok(());
    }

    // Defer so Discord doesn't time out while we reply
    ctx.defer_ephemeral().await?;

    // make the odds more tail heavy.
    let messages: &[&str] = if rand::random_bool(0.3) {
        &data::coin_flip::HEADS
    } else {
        &data::coin_flip::TAILS
    };

    let line = *messages
        .choose(&mut rand::rng())
        .expect("coin flip messages are not empty");

    message.reply_ping(ctx, line).await?;

    ctx.say("Done.").await?;

    let Some(guild_id) = ctx.guild_id() else {
        ctx.say("This only works in a server.").await?;
        return Ok(());
    };

    if let Err(e) = db::record(
        &ctx.data().db,
        db::Stat::CoinFlip,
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
        "Coin Flip: user {} on message {} in {}, guild: {:?}",
        ctx.author().name,
        message.channel_id,
        channel_name,
        guild_name
    );

    Ok(())
}
