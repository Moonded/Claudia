use crate::{Context, Error, db, error, log};
use poise::serenity_prelude as serenity;
use std::env;

#[poise::command(
    context_menu_command = "React thumbs down",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150,
    guild_only
)]
pub async fn thumbs_down(
    ctx: Context<'_>,
    #[description = "React with a custom thumbs down emoji."] message: serenity::Message,
) -> Result<(), Error> {
    if message.author.bot {
        return Ok(());
    }

    let token: u64 = env::var("THUMBS_DOWN")
        .expect("Missing EYE")
        .parse::<u64>()
        .expect("Coulnd't parse emoji ID.");

    message
        .react(
            ctx,
            serenity::ReactionType::Custom {
                animated: false,
                id: serenity::EmojiId::new(token),
                name: Some("thumbs_down".to_string()),
            },
        )
        .await?;

    ctx.say("Done.").await?;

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
        "Thumbs down emoji: user {} on message {} in {}, guild: {:?}",
        ctx.author().name,
        message.channel_id,
        channel_name,
        guild_name
    );

    let Some(guild_id) = ctx.guild_id() else {
        ctx.say("This only works in a server.").await?;
        return Ok(());
    };

    if let Err(e) = db::record(
        &ctx.data().db,
        db::Stat::ThumbsDown,
        guild_id.get(),
        ctx.author().id.get(),
    )
    .await
    {
        error!("Failed to record agree stat: {}", e);
    }

    Ok(())
}
