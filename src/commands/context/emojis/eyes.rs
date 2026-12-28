use crate::{Context, Error, log};
use poise::serenity_prelude as serenity;

#[poise::command(
    context_menu_command = "React Eyes",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150
)]
pub async fn eyes(
    ctx: Context<'_>,
    #[description = "React with a custom eye emoji."] message: serenity::Message,
) -> Result<(), Error> {
    if message.author.bot {
        return Ok(());
    }

    message
        .react(
            ctx,
            serenity::ReactionType::Custom {
                animated: false,
                id: serenity::EmojiId::new(1586802226452762827),
                name: Some("eyes".to_string()),
            },
        )
        .await?;
    let channel_name = message.channel_id.name(ctx).await?;

    log!(
        r#"Eyes emoji: user {} on message {} in {}, guild {:?}"#,
        ctx.author().name,
        message.channel_id,
        channel_name,
        ctx.guild_id()
            .map_or_else(|| "DM".to_string(), |id| id.to_string()),
    );

    ctx.say("Done.").await?;
    Ok(())
}
