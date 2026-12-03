mod common;

use axum::http::StatusCode;
use serde_json::json;

use common::app::{assert_status, json, setup_app};
use common::fixtures::{seed_universe, seed_user};

#[tokio::test]
async fn published_lore_entry_like_toggles_and_notifies_owner_activity() {
    let Some(app) = setup_app().await else { return };
    let owner = seed_user(&app.pool, "lore_like_owner").await;
    let fan = seed_user(&app.pool, "lore_like_fan").await;
    let universe = seed_universe(&app.pool, owner.user_id, "Lore Like U").await;
    let owner_token = app.register_user(&owner);
    let fan_token = app.register_user(&fan);

    let created = app
        .post_json(
            &format!("/universes/{}/codex/entries", universe.id),
            Some(&owner_token),
            json!({
                "kind": "character",
                "slug": "mira",
                "title": "Mira",
                "summary": "A pilot",
                "publish_state": "published"
            }),
        )
        .await;
    assert_status(&created, StatusCode::OK);
    let entry_id = json(created).await["id"].as_str().unwrap().to_string();
    let path = format!("/codex/entries/{entry_id}/like");

    let anon = app.post_json(&path, None, json!({})).await;
    assert_status(&anon, StatusCode::UNAUTHORIZED);

    let status0 = app.get(&path, Some(&fan_token)).await;
    assert_status(&status0, StatusCode::OK);
    assert_eq!(json(status0).await["liked"], false);

    let like = app.post_json(&path, Some(&fan_token), json!({})).await;
    assert_status(&like, StatusCode::OK);
    assert_eq!(json(like).await["liked"], true);

    let activity = app
        .get("/activity-notifications?limit=10", Some(&owner_token))
        .await;
    assert_status(&activity, StatusCode::OK);
    let body = json(activity).await;
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["kind"], "lore_entry_liked");
    assert_eq!(items[0]["lore_entry_id"], entry_id);
    assert_eq!(items[0]["lore_entry_title"], "Mira");
    assert_eq!(items[0]["actor_id"], fan.user_id.to_string());
    assert_eq!(items[0]["universe_id"], universe.id.to_string());

    let avisos = app.get("/notifications?limit=10", Some(&owner_token)).await;
    assert_status(&avisos, StatusCode::OK);
    assert!(
        json(avisos).await["items"].as_array().unwrap().is_empty(),
        "lore likes stay out of avisos"
    );

    let unlike = app.post_json(&path, Some(&fan_token), json!({})).await;
    assert_status(&unlike, StatusCode::OK);
    assert_eq!(json(unlike).await["liked"], false);

    let after_unlike = app
        .get("/activity-notifications?limit=10", Some(&owner_token))
        .await;
    assert_eq!(
        json(after_unlike).await["items"].as_array().unwrap().len(),
        1,
        "unlike does not emit another activity notification"
    );

    let self_like = app.post_json(&path, Some(&owner_token), json!({})).await;
    assert_status(&self_like, StatusCode::OK);
    assert_eq!(json(self_like).await["liked"], true);
    let after_self = app
        .get("/activity-notifications?limit=10", Some(&owner_token))
        .await;
    assert_eq!(
        json(after_self).await["items"].as_array().unwrap().len(),
        1,
        "liking your own Lore Entry does not notify you"
    );

    let draft = app
        .post_json(
            &format!("/universes/{}/codex/entries", universe.id),
            Some(&owner_token),
            json!({
                "kind": "place",
                "slug": "dock",
                "title": "Dock",
                "publish_state": "draft"
            }),
        )
        .await;
    assert_status(&draft, StatusCode::OK);
    let draft_id = json(draft).await["id"].as_str().unwrap().to_string();
    let draft_like = app
        .post_json(
            &format!("/codex/entries/{draft_id}/like"),
            Some(&fan_token),
            json!({}),
        )
        .await;
    assert_status(&draft_like, StatusCode::NOT_FOUND);
}
