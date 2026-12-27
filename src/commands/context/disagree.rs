use crate::{Context, Error, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

pub const MESSAGES: [&str; 50] = [
    "No, I don't think so.",
    "I disagree.",
    "I see it differently.",
    "Not really.",
    "I'm not so sure about that.",
    "That doesn't add up to me.",
    "I have to disagree.",
    "Nah.",
    "I don't agree with that.",
    "Hmm, not convinced.",
    "I get your point, but no.",
    "I'd say the opposite.",
    "That's not how I see it.",
    "Hard disagree.",
    "-1",
    "I don't buy it.",
    "Are you sure about that?",
    "I'm against this.",
    "Not quite.",
    "I think you're missing something.",
    "That's debatable.",
    "I can't get behind this.",
    "Sorry, but no.",
    "I wouldn't go that far.",
    "Count me out.",
    "I have my doubts.",
    "That's not my experience.",
    "I'm going to push back on that.",
    "Respectfully, no.",
    "I don't see it that way.",
    "That's a stretch.",
    "I'm not on board.",
    "Disagree, and here's why.",
    "I don't think that would work.",
    "Not for me.",
    "I'd have to pass.",
    "That seems off.",
    "I'm not sold.",
    "We'll have to agree to disagree.",
    "Nope, not this time.",
    "I see the appeal, but no.",
    "That's where you lose me.",
    "I think it's the other way around.",
    "No way.",
    "I can't say I agree.",
    "That argument doesn't hold up for me.",
    "I'd rather not.",
    "I'm on the other side of this one.",
    "Interesting, but I disagree.",
    "L take.",
];

#[poise::command(
    context_menu_command = "disagree",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150
)]
pub async fn disagree(
    ctx: Context<'_>,
    #[description = "disagree"] message: serenity::Message,
) -> Result<(), Error> {
    // Defer so Discord doesn't time out while we react and reply
    ctx.defer_ephemeral().await?;

    let line = *MESSAGES
        .choose(&mut rand::rng())
        .expect("MESSAGES is not empty");

    message.reply_ping(ctx, line).await?;

    log!(
        r#"disagree: user {} ({}) on message {} in channel {}, guild {:?}: "{}""#,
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
