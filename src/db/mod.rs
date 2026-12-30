use crate::Error;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;

pub async fn connect(url: &str) -> Result<PgPool, Error> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(url)
        .await?;

    sqlx::migrate!("./src/migrations").run(&pool).await?;

    Ok(pool)
}

#[derive(Clone, Copy)]
pub enum Stat {
    Agree,
    Disagree,
    CoinFlip,
    Name,
    Project,
    Refuse,
    Summon,
    Eyes,
    ThumbsDown,
    ThumbsUp, // add the rest as you need them
}

impl Stat {
    fn column(self) -> &'static str {
        match self {
            Stat::Agree => "agree",
            Stat::Disagree => "disagree",
            Stat::CoinFlip => "coin_flip",
            Stat::Name => "name",
            Stat::Project => "project",
            Stat::Summon => "summon",
            Stat::Eyes => "eyes",
            Stat::ThumbsDown => "thumbs_down",
            Stat::Refuse => "refuse",
            Stat::ThumbsUp => "thumbs_up",
        }
    }
}

pub async fn record(
    pool: &PgPool,
    stat: Stat,
    guild_id: u64,
    user_id: u64,
) -> Result<(), sqlx::Error> {
    let col = stat.column();
    let mut tx = pool.begin().await?;

    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO global_stats (guild_id, {col}) VALUES ($1, 1)
         ON CONFLICT (guild_id) DO UPDATE SET {col} = global_stats.{col} + 1"
    )))
    .bind(guild_id as i64)
    .execute(&mut *tx)
    .await?;

    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO user_stats (guild_id, user_id, {col}) VALUES ($1, $2, 1)
         ON CONFLICT (guild_id, user_id) DO UPDATE SET {col} = user_stats.{col} + 1"
    )))
    .bind(guild_id as i64)
    .bind(user_id as i64)
    .execute(&mut *tx)
    .await?;

    tx.commit().await
}
