use crate::{Context, Error, db, error, log};
use poise::serenity_prelude as serenity;

#[poise::command(
    context_menu_command = "React thumbs up",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150,
    guild_only
)]
pub async fn thumbs_up(
    ctx: Context<'_>,
    #[description = "React with a custom thumbs up emoji."] message: serenity::Message,
) -> Result<(), Error> {
    if message.author.bot {
        return Ok(());
    }

    message
        .react(
            ctx,
            serenity::ReactionType::Custom {
                animated: false,
                id: serenity::EmojiId::new(1586797443649904650),
                name: Some("thumbs_up".to_string()),
            },
        )
        .await?;
    let channel_name = message.channel_id.name(ctx).await?;
    let guild_name = ctx
        .guild()
        .map(|guild| guild.name.clone())
        .unwrap_or_else(|| "Unknown".to_string());

    log!(
        "Thumbs up emoji: user {} on message {} in {}, guild: {:?}",
        ctx.author().name,
        message.channel_id,
        channel_name,
        guild_name
    );

    ctx.say("Done.").await?;

    let Some(guild_id) = ctx.guild_id() else {
        ctx.say("This only works in a server.").await?;
        return Ok(());
    };

    if let Err(e) = db::record(
        &ctx.data().db,
        db::Stat::ThumbsUp,
        guild_id.get(),
        ctx.author().id.get(),
    )
    .await
    {
        error!("Failed to record agree stat: {}", e);
    }

    Ok(())
}
