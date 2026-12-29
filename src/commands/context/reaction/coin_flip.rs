use crate::{Context, Error, data, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

#[poise::command(
    context_menu_command = "Coin Flip",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150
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

    // 50/50 between heads and tails, then a random line for that side
    let messages: &[&str] = if rand::random::<bool>() {
        &data::coin_flip::HEADS
    } else {
        &data::coin_flip::TAILS
    };

    let line = *messages
        .choose(&mut rand::rng())
        .expect("coin flip messages are not empty");

    message.reply_ping(ctx, line).await?;
    let channel_name = message.channel_id.name(ctx).await?;

    log!(
        "Coin Flip: user {} on message {} in {}, guild {:?}",
        ctx.author().name,
        message.id,
        channel_name,
        ctx.guild_id()
            .map_or_else(|| "DM".to_string(), |id| id.to_string()),
    );

    ctx.say("Done.").await?;
    Ok(())
}
