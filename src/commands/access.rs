use crate::{Context, Error};
use poise::serenity_prelude as serenity;

#[poise::command(
    slash_command,
    ephemeral,
    guild_only,
    default_member_permissions = "MANAGE_GUILD",
    required_permissions = "MANAGE_GUILD",
    owners_only
)]
pub async fn grant_access(
    ctx: Context<'_>,
    #[description = "ID of the person to notify"] user_id: String,
) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;

    let Some(id) = user_id.trim().parse::<u64>().ok().filter(|&id| id != 0) else {
        ctx.say("That isn't a valid user ID.").await?;
        return Ok(());
    };
    let user_id = serenity::UserId::new(id);

    let sent = async {
        let dm = user_id.create_dm_channel(ctx).await?;
        dm.send_message(
            ctx,
            serenity::CreateMessage::new().content("You have recieved the access. Use the context menu for the commands. \n right click a message -> apps. \n\n Messages in the following channels can be reacted to: \n  https://discord.com/channels/717692382849663036/795081899756224572 \n https://discord.com/channels/717692382849663036/906921029551652875 \n https://discord.com/channels/717692382849663036/717720163608428625 \n https://discord.com/channels/717692382849663036/786930801786617856 \n https://discord.com/channels/717692382849663036/807775564333056020 \n https://discord.com/channels/717692382849663036/789711087158820864"),
        )
        .await
    }
    .await;

    match sent {
        Ok(_) => {
            ctx.say(format!("Sent the DM to <@{user_id}>.")).await?;
        }
        Err(e) => {
            ctx.say(format!("Couldn't DM that user: {e}")).await?;
        }
    }

    Ok(())
}
