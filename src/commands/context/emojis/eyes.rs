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

    log!(
        r#"eyes emoji: user {} ({}) on message {} in channel {}, guild {:?}"#,
        ctx.author().name,
        ctx.author().id,
        message.id,
        message.channel_id,
        ctx.guild_id(),
    );

    ctx.say("Done.").await?;
    Ok(())
}
