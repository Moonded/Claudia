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
    ThumbsUp,
}

impl Stat {
    fn column(self) -> &'static str {
        match self {
            Stat::Agree => "agree",
            Stat::Disagree => "disagree",
            Stat::CoinFlip => "coin_flip",
            Stat::Name => "name",
            Stat::Project => "project",
            Stat::Refuse => "refuse",
            Stat::Summon => "summon",
            Stat::Eyes => "eyes_emoji",
            Stat::ThumbsDown => "thumbs_down_emoji",
            Stat::ThumbsUp => "thumbs_up_emoji",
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

#[derive(Default, sqlx::FromRow)]
pub struct Counts {
    pub eyes_emoji: i32,
    pub thumbs_down_emoji: i32,
    pub thumbs_up_emoji: i32,
    pub agree: i32,
    pub coin_flip: i32,
    pub disagree: i32,
    pub name: i32,
    pub project: i32,
    pub refuse: i32,
    pub summon: i32,
}

pub async fn user_counts(
    pool: &PgPool,
    guild_id: u64,
    user_id: u64,
) -> Result<Counts, sqlx::Error> {
    let row = sqlx::query_as::<_, Counts>(
        "SELECT * FROM user_stats WHERE guild_id = $1 AND user_id = $2",
    )
    .bind(guild_id as i64)
    .bind(user_id as i64)
    .fetch_optional(pool)
    .await?;

    Ok(row.unwrap_or_default())
}

pub async fn guild_counts(pool: &PgPool, guild_id: u64) -> Result<Counts, sqlx::Error> {
    let row = sqlx::query_as::<_, Counts>("SELECT * FROM global_stats WHERE guild_id = $1")
        .bind(guild_id as i64)
        .fetch_optional(pool)
        .await?;

    Ok(row.unwrap_or_default())
}
