use crate::{Context, Error, log};
use poise::serenity_prelude as serenity;

#[poise::command(
    context_menu_command = "React thumbs down",
    ephemeral,
    guild_cooldown = 10,
    member_cooldown = 150
)]
pub async fn thumbs_down(
    ctx: Context<'_>,
    #[description = "React with a custom thumbs down emoji."] message: serenity::Message,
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
                name: Some("thumbs_down".to_string()),
            },
        )
        .await?;

    log!(
        r#"down emoji: user {} ({}) on message {} in channel {}, guild {:?}"#,
        ctx.author().name,
        ctx.author().id,
        message.id,
        message.channel_id,
        ctx.guild_id(),
    );

    ctx.say("Done.").await?;
    Ok(())
}
