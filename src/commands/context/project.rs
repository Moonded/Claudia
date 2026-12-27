use crate::{Context, Error, log};
use poise::serenity_prelude as serenity;
use rand::seq::IndexedRandom;

const MESSAGES: [&str; 15] = [
    "I saw your project and my inner nerd started barking. Can I help before he wakes the neighbors?",
    "I come bearing free labor and questionable jokes. You may accept one or both.",
    "Need a second pair of eyes? Mine are only slightly used.",
    "I'd love to help. My skills include Googling with confidence and nodding thoughtfully.",
    "This looks awesome. Is there room for one more person to stare at error messages?",
    "I volunteer as tribute for whatever bug you've been avoiding.",
    "Hire me! My rates are zero dollars and one 'nice job' per week.",
    "I can't promise I'll fix things, but I can promise to break them in new and educational ways.",
    "Your project called. It said it wants a sidekick.",
    "I've got free time and a keyboard, which is a dangerous combination. Point me at something.",
    "Need help? I'm great at saying 'huh, that's weird' until the problem gets scared and leaves.",
    "Can I join? I brought imaginary snacks for the whole team.",
    "I'm not saying you need me, but Batman had Robin, and Shrek had Donkey. I'm willing to be Donkey.",
    "Looking for a tester? I have a natural talent for clicking the one button nobody was supposed to click.",
    "Let me help, and in return I'll only say 'it works on my machine' twice a day.",
];

#[poise::command(
    context_menu_command = "project",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150
)]
pub async fn project(
    ctx: Context<'_>,
    #[description = "project"] message: serenity::Message,
) -> Result<(), Error> {
    // Defer so Discord doesn't time out while we react and reply
    ctx.defer_ephemeral().await?;

    let line = *MESSAGES
        .choose(&mut rand::rng())
        .expect("MESSAGES is not empty");

    message.reply_ping(ctx, line).await?;

    log!(
        r#"projects: user {} ({}) on message {} in channel {}, guild {:?}: "{}""#,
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
