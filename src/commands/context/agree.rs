use crate::{Context, Error, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

pub const MESSAGES: [&str; 50] = [
    "Yes, totally.",
    "I agree.",
    "Exactly my thoughts.",
    "100% this.",
    "You're right.",
    "Couldn't have said it better.",
    "That makes sense.",
    "Same here.",
    "Absolutely.",
    "Facts.",
    "I'm with you on that.",
    "Good point.",
    "Definitely.",
    "This is so true.",
    "+1",
    "I was just about to say that.",
    "You nailed it.",
    "For sure.",
    "I second this.",
    "Spot on.",
    "Yep, sounds right.",
    "No argument from me.",
    "I feel the same way.",
    "That's a great idea.",
    "Count me in.",
    "Big yes from me.",
    "I'm on board.",
    "Well said.",
    "True that.",
    "I can't argue with that.",
    "You've got a point.",
    "That's exactly it.",
    "I'm all for it.",
    "Sounds good to me.",
    "Agreed, no question.",
    "That's how I see it too.",
    "You read my mind.",
    "I support this.",
    "Fair enough, I agree.",
    "Yes please!",
    "This gets my vote.",
    "Nothing to add, you're right.",
    "I've been saying this for ages.",
    "Makes total sense to me.",
    "Hard agree.",
    "That's the way to go.",
    "I'm sold.",
    "Right on.",
    "You convinced me.",
    "W take.",
];

#[poise::command(
    context_menu_command = "agree",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150
)]
pub async fn agree(
    ctx: Context<'_>,
    #[description = "agree"] message: serenity::Message,
) -> Result<(), Error> {
    // Defer so Discord doesn't time out while we react and reply
    ctx.defer_ephemeral().await?;

    let line = *MESSAGES
        .choose(&mut rand::rng())
        .expect("MESSAGES is not empty");

    message.reply_ping(ctx, line).await?;

    log!(
        r#"agree: user {} ({}) on message {} in channel {}, guild {:?}: "{}""#,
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
