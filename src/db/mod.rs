use std::str::FromStr;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;

use crate::ids::{AssignmentToken, GameId};

#[derive(Debug, Clone)]
pub struct NewPlayer {
    pub name: String,
    pub target_name: String,
    pub token: AssignmentToken,
}

#[derive(Debug, Clone)]
pub struct PlayerLink {
    pub player_name: String,
    pub token: AssignmentToken,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AssignmentView {
    pub player_name: String,
    pub target_name: String,
}

#[derive(sqlx::FromRow)]
struct PlayerLinkRow {
    player_name: String,
    token: String,
}

pub async fn connect(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    migrate(&pool).await?;
    Ok(pool)
}

pub async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS games (
            id TEXT PRIMARY KEY NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS players (
            token TEXT PRIMARY KEY NOT NULL,
            game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
            position INTEGER NOT NULL,
            player_name TEXT NOT NULL,
            target_name TEXT NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    sqlx::query(
        "CREATE INDEX IF NOT EXISTS players_game_position
         ON players (game_id, position)",
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn create_game(
    pool: &SqlitePool,
    game_id: &GameId,
    players: &[NewPlayer],
) -> Result<(), sqlx::Error> {
    let game_id = game_id.to_string();
    let mut transaction = pool.begin().await?;

    sqlx::query("INSERT INTO games (id) VALUES (?)")
        .bind(&game_id)
        .execute(&mut *transaction)
        .await?;

    for (position, player) in (0_i64..).zip(players) {
        sqlx::query(
            "INSERT INTO players (token, game_id, position, player_name, target_name)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(player.token.to_string())
        .bind(&game_id)
        .bind(position)
        .bind(&player.name)
        .bind(&player.target_name)
        .execute(&mut *transaction)
        .await?;
    }

    transaction.commit().await?;
    Ok(())
}

pub async fn game_links(
    pool: &SqlitePool,
    game_id: &GameId,
) -> Result<Option<Vec<PlayerLink>>, sqlx::Error> {
    let game_id = game_id.to_string();
    let game_exists = sqlx::query_scalar::<_, i64>("SELECT 1 FROM games WHERE id = ?")
        .bind(&game_id)
        .fetch_optional(pool)
        .await?;
    if game_exists.is_none() {
        return Ok(None);
    }

    let rows = sqlx::query_as::<_, PlayerLinkRow>(
        "SELECT player_name, token
         FROM players
         WHERE game_id = ?
         ORDER BY position",
    )
    .bind(&game_id)
    .fetch_all(pool)
    .await?;

    let links = rows
        .into_iter()
        .map(|row| {
            let token = AssignmentToken::parse(&row.token)
                .map_err(|error| sqlx::Error::Decode(Box::new(error)))?;
            Ok(PlayerLink {
                player_name: row.player_name,
                token,
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;

    Ok(Some(links))
}

pub async fn assignment_by_token(
    pool: &SqlitePool,
    token: &AssignmentToken,
) -> Result<Option<AssignmentView>, sqlx::Error> {
    let token = token.to_string();

    sqlx::query_as::<_, AssignmentView>(
        "SELECT player_name, target_name FROM players WHERE token = ?",
    )
    .bind(&token)
    .fetch_optional(pool)
    .await
}
