use sqlx::PgPool;
use uuid::Uuid;

pub async fn has_like(pool: &PgPool, entry_id: Uuid, user_id: Uuid) -> Result<bool, sqlx::Error> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM lore_entry_likes WHERE entry_id = $1 AND user_id = $2",
    )
    .bind(entry_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(count > 0)
}

/// Returns true when a new like row was inserted.
pub async fn insert_like(
    pool: &PgPool,
    entry_id: Uuid,
    user_id: Uuid,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO lore_entry_likes (entry_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(entry_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn delete_like(pool: &PgPool, entry_id: Uuid, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM lore_entry_likes WHERE entry_id = $1 AND user_id = $2")
        .bind(entry_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}
