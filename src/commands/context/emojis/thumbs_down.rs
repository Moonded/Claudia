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
                id: serenity::EmojiId::new(1586798835777150996),
                name: Some("thumbs_down".to_string()),
            },
        )
        .await?;
    let channel_name = message.channel_id.name(ctx).await?;

    log!(
        r#"Thumbs down emoji: user {} on message {} in {}, guild {:?}"#,
        ctx.author().name,
        message.channel_id,
        channel_name,
        ctx.guild_id()
            .map_or_else(|| "DM".to_string(), |id| id.to_string()),
    );

    ctx.say("Done.").await?;
    Ok(())
}
