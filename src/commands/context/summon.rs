use crate::{Context, Error, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

const MESSAGES: [&str; 25] = [
    "You rang?",
    "At your service.",
    "Yes, how may I help?",
    "I'm here. What do you need?",
    "Someone summoned me?",
    "Did I hear my name?",
    "Present and listening.",
    "You wished to speak with me?",
    "How can I be of assistance?",
    "I have arrived.",
    "What can I do for you?",
    "Ready when you are.",
    "You needed me?",
    "I'm all ears.",
    "Was that a summons I heard?",
    "Reporting for duty.",
    "Yes? You have my attention.",
    "What seems to be the matter?",
    "Here, as requested.",
    "You beckoned?",
    "Speak, and I shall listen.",
    "Awaiting your instructions.",
    "Did somebody need me?",
    "What brings you to me?",
    "I'm listening. Go ahead.",
];

#[poise::command(
    context_menu_command = "calling",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150
)]
pub async fn calling(
    ctx: Context<'_>,
    #[description = "calling"] message: serenity::Message,
) -> Result<(), Error> {
    // Defer so Discord doesn't time out while we react and reply
    ctx.defer_ephemeral().await?;

    let line = *MESSAGES
        .choose(&mut rand::rng())
        .expect("MESSAGES is not empty");

    message.reply_ping(ctx, line).await?;

    log!(
        r#"summon: user {} ({}) on message {} in channel {}, guild {:?}: "{}""#,
        ctx.author().name,
        ctx.author().id,
        message.id,
        message.channel_id,
        ctx.guild_id(),
        line
    );

    ctx.say("Done.").await?;
    Ok(())
}
