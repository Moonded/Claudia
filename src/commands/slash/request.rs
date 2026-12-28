use crate::{Context, Error, error, log};
use poise::serenity_prelude as serenity;

// The user who receives access requests
const ADMIN_ID: serenity::UserId = serenity::UserId::new(220278978898821121);

#[poise::command(slash_command, ephemeral, user_cooldown = 604800)]
pub async fn request_access(ctx: Context<'_>) -> Result<(), Error> {
    // Defer so Discord doesn't time out while we send the DM
    ctx.defer_ephemeral().await?;

    let requester = ctx.author();
    let content = format!(
        "Access requested by `{}` (ID: `{}`)",
        requester.name, requester.id
    );

    let sent = async {
        let dm = ADMIN_ID.create_dm_channel(ctx).await?;
        dm.send_message(ctx, serenity::CreateMessage::new().content(content))
            .await
    }
    .await;

    match sent {
        Ok(_) => {
            ctx.say("Your request has been sent.\nPlease enable your DMs for this Bot to recieve the grant message.").await?;
            log!(
                "request_access: sent request from {} ({})",
                requester.name,
                requester.id
            );
        }
        Err(e) => {
            error!(
                "request_access: failed to DM admin {} for request from {} ({}): {:?}",
                ADMIN_ID, requester.name, requester.id, e
            );
            ctx.say("I couldn't send your request. Please contact an admin directly.")
                .await?;
        }
    }

    Ok(())
}
