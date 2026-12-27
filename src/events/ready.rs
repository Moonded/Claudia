use crate::{Error, log};
use poise::serenity_prelude as serenity;

pub fn ready(event: &serenity::FullEvent) -> Result<(), Error> {
    if let serenity::FullEvent::Ready { data_about_bot } = event {
        log!(
            "Logged into {}. Running on {} server(s).",
            data_about_bot.user.name,
            data_about_bot.guilds.len()
        )
    }

    Ok(())
}
