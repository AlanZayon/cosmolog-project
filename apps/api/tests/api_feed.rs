mod common;

use axum::http::StatusCode;
use sqlx::PgPool;
use uuid::Uuid;

use common::app::{assert_status, json, setup_app};
use common::fixtures::{seed_story, seed_universe, seed_user};

async fn seed_lore_entry(pool: &PgPool, universe_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        r#"
        INSERT INTO lore_entries (
            universe_id, kind, slug, title, summary, cover_image_url, publish_state
        )
        VALUES ($1, 'character', 'ada', 'Ada', 'Navigator of the harbor', 'https://cdn.example/ada.png', 'published')
        RETURNING id
        "#,
    )
    .bind(universe_id)
    .fetch_one(pool)
    .await
    .expect("seed lore entry")
}

#[tokio::test]
async fn feed_returns_ranked_items_anonymously() {
    let Some(app) = setup_app().await else { return };
    let author = seed_user(&app.pool, "feed_author").await;
    seed_story(
        &app.pool,
        author.user_id,
        "Feed Story",
        "short_story",
        None,
        None,
    )
    .await;

    let response = app.get("/feed?limit=10", None).await;
    assert_status(&response, StatusCode::OK);

    let body = json(response).await;
    let items = body.as_array().expect("feed array");
    assert!(!items.is_empty());
    let story = items
        .iter()
        .find(|item| item["type"] == "story")
        .expect("story item");
    assert_eq!(story["payload"]["title"], "Feed Story");
    assert_eq!(story["payload"]["author"]["username"], "feed_author");
}

#[tokio::test]
async fn feed_accepts_authenticated_viewer() {
    let Some(app) = setup_app().await else { return };
    let author = seed_user(&app.pool, "feed_viewer_author").await;
    seed_story(
        &app.pool,
        author.user_id,
        "Viewer Story",
        "short_story",
        None,
        None,
    )
    .await;
    let viewer = seed_user(&app.pool, "feed_viewer").await;
    let token = app.register_user(&viewer);

    let response = app.get("/feed?limit=5", Some(&token)).await;
    assert_status(&response, StatusCode::OK);
    let body = json(response).await;
    assert!(body.as_array().is_some());
}

#[tokio::test]
async fn feed_includes_published_lore_entry_card() {
    let Some(app) = setup_app().await else { return };
    let author = seed_user(&app.pool, "feed_lore_author").await;
    let universe = seed_universe(&app.pool, author.user_id, "Harbor Codex").await;
    let entry_id = seed_lore_entry(&app.pool, universe.id).await;

    let response = app.get("/feed?limit=10", None).await;
    assert_status(&response, StatusCode::OK);
    let body = json(response).await;
    let items = body.as_array().expect("feed array");
    let card = items
        .iter()
        .find(|item| item["type"] == "lore_entry")
        .expect("lore_entry item");

    assert_eq!(card["id"], entry_id.to_string());
    assert_eq!(card["payload"]["id"], entry_id.to_string());
    assert_eq!(card["payload"]["kind"], "character");
    assert_eq!(card["payload"]["slug"], "ada");
    assert_eq!(card["payload"]["title"], "Ada");
    assert_eq!(card["payload"]["summary"], "Navigator of the harbor");
    assert_eq!(
        card["payload"]["coverImageUrl"],
        "https://cdn.example/ada.png"
    );
    assert_eq!(card["payload"]["author"]["username"], "feed_lore_author");
    assert_eq!(card["payload"]["author"]["id"], author.user_id.to_string());
    assert_eq!(card["payload"]["universe"]["title"], "Harbor Codex");
    assert_eq!(card["payload"]["universe"]["id"], universe.id.to_string());
    assert!(card["payload"]["createdAt"].is_string());
    assert!(card["ranking_score"].is_number());
}
