use crate::{Context, Error, db};

/// Show your stats and the server totals
#[poise::command(slash_command, guild_only, ephemeral)]
pub async fn stats(ctx: Context<'_>) -> Result<(), Error> {
    let Some(guild_id) = ctx.guild_id() else {
        return Ok(());
    };

    let pool = &ctx.data().db;
    let you = db::user_counts(pool, guild_id.get(), ctx.author().id.get()).await?;
    let all = db::guild_counts(pool, guild_id.get()).await?;

    let rows = [
        ("Eyes", you.eyes_emoji, all.eyes_emoji),
        ("Thumbs down", you.thumbs_down_emoji, all.thumbs_down_emoji),
        ("Thumbs up", you.thumbs_up_emoji, all.thumbs_up_emoji),
        ("Agree", you.agree, all.agree),
        ("Coin flip", you.coin_flip, all.coin_flip),
        ("Disagree", you.disagree, all.disagree),
        ("Name", you.name, all.name),
        ("Project", you.project, all.project),
        ("Refuse", you.refuse, all.refuse),
        ("Summon", you.summon, all.summon),
    ];

    let mut text = String::from("**Stats** (you / server)\n");
    for (label, mine, total) in rows {
        text.push_str(&format!("{label}: {mine} / {total}\n"));
    }

    ctx.say(text).await?;
    Ok(())
}
