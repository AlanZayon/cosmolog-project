mod common;

use axum::http::StatusCode;
use sqlx::PgPool;
use uuid::Uuid;

use common::app::{assert_status, json, setup_app};
use common::fixtures::{seed_arc, seed_story, seed_universe, seed_user};

async fn seed_lore_entry(
    pool: &PgPool,
    universe_id: Uuid,
    kind: &str,
    slug: &str,
    title: &str,
    publish_state: &str,
    deleted: bool,
) -> Uuid {
    sqlx::query_scalar(
        r#"
        INSERT INTO lore_entries (
            universe_id, kind, slug, title, summary, cover_image_url, publish_state, deleted_at
        )
        VALUES (
            $1, $2, $3, $4, $5, $6, $7,
            CASE WHEN $8 THEN now() ELSE NULL END
        )
        RETURNING id
        "#,
    )
    .bind(universe_id)
    .bind(kind)
    .bind(slug)
    .bind(title)
    .bind("A short lore summary")
    .bind("https://cdn.example/lore-cover.png")
    .bind(publish_state)
    .bind(deleted)
    .fetch_one(pool)
    .await
    .expect("seed lore entry")
}

async fn set_lore_age(pool: &PgPool, entry_id: Uuid, hours_ago: f64) {
    sqlx::query(
        "UPDATE lore_entries SET created_at = now() - ($2 * INTERVAL '1 hour') WHERE id = $1",
    )
    .bind(entry_id)
    .bind(hours_ago)
    .execute(pool)
    .await
    .expect("set lore age");
}

fn lore_ids(items: &[(Uuid, String, f64)]) -> Vec<Uuid> {
    items
        .iter()
        .filter(|(_, t, _)| t == "lore_entry")
        .map(|(id, _, _)| *id)
        .collect()
}

async fn set_story_age(pool: &PgPool, story_id: Uuid, hours_ago: f64) {
    sqlx::query("UPDATE stories SET created_at = now() - ($2 * INTERVAL '1 hour') WHERE id = $1")
        .bind(story_id)
        .bind(hours_ago)
        .execute(pool)
        .await
        .expect("set story age");
}

async fn follow_universe(pool: &PgPool, user_id: Uuid, universe_id: Uuid) {
    sqlx::query(
        "INSERT INTO universe_follows (user_id, universe_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(universe_id)
    .execute(pool)
    .await
    .expect("follow universe");
}

async fn like_story(pool: &PgPool, user_id: Uuid, story_id: Uuid) {
    sqlx::query("INSERT INTO likes (user_id, story_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(user_id)
        .bind(story_id)
        .execute(pool)
        .await
        .expect("like story");
}

async fn like_lore_entry(pool: &PgPool, user_id: Uuid, entry_id: Uuid) {
    sqlx::query(
        "INSERT INTO lore_entry_likes (user_id, entry_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(entry_id)
    .execute(pool)
    .await
    .expect("like lore entry");
}

async fn seed_delivery(pool: &PgPool, user_id: Uuid, item_type: &str, item_id: Uuid, count: i32) {
    sqlx::query(
        r#"
        INSERT INTO feed_deliveries (user_id, item_type, item_id, delivery_count, last_delivered_at)
        VALUES ($1, $2, $3, $4, now() - INTERVAL '2 hours')
        ON CONFLICT (user_id, item_type, item_id) DO UPDATE
        SET delivery_count = EXCLUDED.delivery_count,
            last_delivered_at = EXCLUDED.last_delivered_at
        "#,
    )
    .bind(user_id)
    .bind(item_type)
    .bind(item_id)
    .bind(count)
    .execute(pool)
    .await
    .expect("seed delivery");
}

async fn call_get_feed(
    pool: &PgPool,
    limit: i32,
    viewer_id: Option<Uuid>,
) -> Vec<(Uuid, String, f64)> {
    let rows = sqlx::query_as::<_, (Uuid, String, f64)>(
        "SELECT id, type, ranking_score FROM public.get_feed($1, $2)",
    )
    .bind(limit)
    .bind(viewer_id)
    .fetch_all(pool)
    .await
    .expect("get_feed");
    rows
}

fn story_ids(items: &[(Uuid, String, f64)]) -> Vec<Uuid> {
    items
        .iter()
        .filter(|(_, t, _)| t == "story")
        .map(|(id, _, _)| *id)
        .collect()
}

#[tokio::test]
async fn followed_story_ranks_above_unfollowed_same_age() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_follow_viewer").await;
    let author_a = seed_user(&app.pool, "rank_follow_a").await;
    let author_b = seed_user(&app.pool, "rank_follow_b").await;

    let followed = seed_universe(&app.pool, author_a.user_id, "Followed U").await;
    let other = seed_universe(&app.pool, author_b.user_id, "Other U").await;
    follow_universe(&app.pool, viewer.user_id, followed.id).await;

    let s_followed = seed_story(
        &app.pool,
        author_a.user_id,
        "Followed Story",
        "short_story",
        Some(followed.id),
        None,
    )
    .await;
    let s_other = seed_story(
        &app.pool,
        author_b.user_id,
        "Other Story",
        "short_story",
        Some(other.id),
        None,
    )
    .await;
    set_story_age(&app.pool, s_followed.id, 2.0).await;
    set_story_age(&app.pool, s_other.id, 2.0).await;

    let items = call_get_feed(&app.pool, 20, Some(viewer.user_id)).await;
    let ids = story_ids(&items);
    let pos_followed = ids.iter().position(|id| *id == s_followed.id);
    let pos_other = ids.iter().position(|id| *id == s_other.id);
    assert!(pos_followed.is_some(), "followed story present");
    assert!(pos_other.is_some(), "other story present");
    assert!(
        pos_followed.unwrap() < pos_other.unwrap(),
        "followed story should rank above unfollowed"
    );
}

#[tokio::test]
async fn own_story_ranks_below_peer_same_age() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_own_viewer").await;
    let peer = seed_user(&app.pool, "rank_own_peer").await;

    let own_u = seed_universe(&app.pool, viewer.user_id, "Own U").await;
    let peer_u = seed_universe(&app.pool, peer.user_id, "Peer U").await;

    let own_story = seed_story(
        &app.pool,
        viewer.user_id,
        "My Story",
        "short_story",
        Some(own_u.id),
        None,
    )
    .await;
    let peer_story = seed_story(
        &app.pool,
        peer.user_id,
        "Peer Story",
        "short_story",
        Some(peer_u.id),
        None,
    )
    .await;
    set_story_age(&app.pool, own_story.id, 1.0).await;
    set_story_age(&app.pool, peer_story.id, 1.0).await;

    let items = call_get_feed(&app.pool, 20, Some(viewer.user_id)).await;
    let ids = story_ids(&items);
    let pos_own = ids.iter().position(|id| *id == own_story.id);
    let pos_peer = ids.iter().position(|id| *id == peer_story.id);
    assert!(pos_own.is_some() && pos_peer.is_some());
    assert!(
        pos_peer.unwrap() < pos_own.unwrap(),
        "own story should rank below peer story of same age"
    );
}

#[tokio::test]
async fn engagement_beats_small_age_gap() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_eng_viewer").await;
    let author = seed_user(&app.pool, "rank_eng_author").await;
    let likers: Vec<_> = {
        let mut v = Vec::new();
        for i in 0..12 {
            v.push(seed_user(&app.pool, &format!("rank_eng_liker_{i}")).await);
        }
        v
    };

    let u = seed_universe(&app.pool, author.user_id, "Eng U").await;
    let popular = seed_story(
        &app.pool,
        author.user_id,
        "Popular Story",
        "short_story",
        Some(u.id),
        None,
    )
    .await;
    let fresh = seed_story(
        &app.pool,
        author.user_id,
        "Fresh Quiet Story",
        "short_story",
        Some(u.id),
        None,
    )
    .await;

    // Popular is 4h older; many likes should still win.
    set_story_age(&app.pool, popular.id, 5.0).await;
    set_story_age(&app.pool, fresh.id, 1.0).await;
    for l in &likers {
        like_story(&app.pool, l.user_id, popular.id).await;
    }

    let items = call_get_feed(&app.pool, 20, Some(viewer.user_id)).await;
    let ids = story_ids(&items);
    let pos_popular = ids.iter().position(|id| *id == popular.id);
    let pos_fresh = ids.iter().position(|id| *id == fresh.id);
    assert!(pos_popular.is_some() && pos_fresh.is_some());
    assert!(
        pos_popular.unwrap() < pos_fresh.unwrap(),
        "engaged story should beat slightly fresher quiet story"
    );
}

#[tokio::test]
async fn author_diversity_lets_second_author_into_top() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_div_viewer").await;
    let author_a = seed_user(&app.pool, "rank_div_a").await;
    let author_b = seed_user(&app.pool, "rank_div_b").await;

    let u_a = seed_universe(&app.pool, author_a.user_id, "Div A").await;
    let u_b = seed_universe(&app.pool, author_b.user_id, "Div B").await;

    let mut a_stories = Vec::new();
    for i in 0..5 {
        let s = seed_story(
            &app.pool,
            author_a.user_id,
            &format!("A Story {i}"),
            "short_story",
            Some(u_a.id),
            None,
        )
        .await;
        set_story_age(&app.pool, s.id, 0.5 + i as f64 * 0.1).await;
        a_stories.push(s.id);
    }
    let b_story = seed_story(
        &app.pool,
        author_b.user_id,
        "B Story",
        "short_story",
        Some(u_b.id),
        None,
    )
    .await;
    set_story_age(&app.pool, b_story.id, 0.6).await;

    let items = call_get_feed(&app.pool, 10, Some(viewer.user_id)).await;
    let top3: Vec<Uuid> = story_ids(&items).into_iter().take(3).collect();
    assert!(
        top3.contains(&b_story.id),
        "author B should appear in top 3 despite author A flooding: {:?}",
        top3
    );
}

#[tokio::test]
async fn high_delivery_count_damps_story() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_seen_viewer").await;
    let author = seed_user(&app.pool, "rank_seen_author").await;
    let u = seed_universe(&app.pool, author.user_id, "Seen U").await;

    let repeated = seed_story(
        &app.pool,
        author.user_id,
        "Seen Often",
        "short_story",
        Some(u.id),
        None,
    )
    .await;
    let fresh = seed_story(
        &app.pool,
        author.user_id,
        "Not Seen",
        "short_story",
        Some(u.id),
        None,
    )
    .await;
    set_story_age(&app.pool, repeated.id, 1.0).await;
    set_story_age(&app.pool, fresh.id, 1.0).await;
    seed_delivery(&app.pool, viewer.user_id, "story", repeated.id, 8).await;

    let items = call_get_feed(&app.pool, 20, Some(viewer.user_id)).await;
    let ids = story_ids(&items);
    let pos_repeated = ids.iter().position(|id| *id == repeated.id);
    let pos_fresh = ids.iter().position(|id| *id == fresh.id);
    assert!(pos_repeated.is_some() && pos_fresh.is_some());
    assert!(
        pos_fresh.unwrap() < pos_repeated.unwrap(),
        "heavily delivered story should rank lower"
    );
}

#[tokio::test]
async fn empty_followed_and_single_story_arc_excluded() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_card_viewer").await;
    let author = seed_user(&app.pool, "rank_card_author").await;

    let empty_u = seed_universe(&app.pool, author.user_id, "Empty Uni").await;
    let followed_u = seed_universe(&app.pool, author.user_id, "Followed Uni").await;
    follow_universe(&app.pool, viewer.user_id, followed_u.id).await;
    let _followed_story = seed_story(
        &app.pool,
        author.user_id,
        "In Followed",
        "short_story",
        Some(followed_u.id),
        None,
    )
    .await;

    let single_u = seed_universe(&app.pool, author.user_id, "Single Arc Uni").await;
    let single_arc = seed_arc(&app.pool, single_u.id, "Lonely Arc").await;
    let _only = seed_story(
        &app.pool,
        author.user_id,
        "Only In Arc",
        "short_story",
        Some(single_u.id),
        Some(single_arc.id),
    )
    .await;

    let multi_u = seed_universe(&app.pool, author.user_id, "Multi Arc Uni").await;
    let multi_arc = seed_arc(&app.pool, multi_u.id, "Busy Arc").await;
    let s1 = seed_story(
        &app.pool,
        author.user_id,
        "Arc S1",
        "short_story",
        Some(multi_u.id),
        Some(multi_arc.id),
    )
    .await;
    let s2 = seed_story(
        &app.pool,
        author.user_id,
        "Arc S2",
        "short_story",
        Some(multi_u.id),
        Some(multi_arc.id),
    )
    .await;
    set_story_age(&app.pool, s1.id, 1.0).await;
    set_story_age(&app.pool, s2.id, 2.0).await;

    let items = call_get_feed(&app.pool, 50, Some(viewer.user_id)).await;
    let universe_ids: Vec<Uuid> = items
        .iter()
        .filter(|(_, t, _)| t == "universe")
        .map(|(id, _, _)| *id)
        .collect();
    let arc_ids: Vec<Uuid> = items
        .iter()
        .filter(|(_, t, _)| t == "arc")
        .map(|(id, _, _)| *id)
        .collect();

    assert!(
        !universe_ids.contains(&empty_u.id),
        "empty universe must not appear"
    );
    assert!(
        !universe_ids.contains(&followed_u.id),
        "already-followed universe must not appear as discovery card"
    );
    assert!(
        !arc_ids.contains(&single_arc.id),
        "arc with a single story must not appear"
    );
    assert!(
        arc_ids.contains(&multi_arc.id),
        "arc with 2+ recent stories should be eligible"
    );
}

#[tokio::test]
async fn same_day_feed_order_is_stable() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_stable_viewer").await;
    let author = seed_user(&app.pool, "rank_stable_author").await;
    let u = seed_universe(&app.pool, author.user_id, "Stable U").await;
    for i in 0..6 {
        let s = seed_story(
            &app.pool,
            author.user_id,
            &format!("Stable {i}"),
            "short_story",
            Some(u.id),
            None,
        )
        .await;
        set_story_age(&app.pool, s.id, i as f64 + 0.5).await;
    }

    let first = call_get_feed(&app.pool, 10, Some(viewer.user_id)).await;
    let second = call_get_feed(&app.pool, 10, Some(viewer.user_id)).await;
    let first_ids: Vec<_> = first.iter().map(|(id, t, _)| (*id, t.clone())).collect();
    let second_ids: Vec<_> = second.iter().map(|(id, t, _)| (*id, t.clone())).collect();
    assert_eq!(first_ids, second_ids, "same-day feed order must be stable");
}

#[tokio::test]
async fn authenticated_feed_records_deliveries() {
    let Some(app) = setup_app().await else { return };
    let author = seed_user(&app.pool, "rank_del_author").await;
    let viewer = seed_user(&app.pool, "rank_del_viewer").await;
    let u = seed_universe(&app.pool, author.user_id, "Del U").await;
    let story = seed_story(
        &app.pool,
        author.user_id,
        "Delivered Story",
        "short_story",
        Some(u.id),
        None,
    )
    .await;
    let token = app.register_user(&viewer);

    let response = app.get("/feed?limit=10", Some(&token)).await;
    assert_status(&response, StatusCode::OK);
    let body = json(response).await;
    assert!(body.as_array().is_some());

    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint
        FROM feed_deliveries
        WHERE user_id = $1 AND item_type = 'story' AND item_id = $2
        "#,
    )
    .bind(viewer.user_id)
    .bind(story.id)
    .fetch_one(&app.pool)
    .await
    .expect("count deliveries");
    assert_eq!(
        count.0, 1,
        "served story should be logged in feed_deliveries"
    );
}

#[tokio::test]
async fn published_feedable_lore_is_eligible_and_drafts_deleted_and_non_wave_are_not() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_lore_elig_viewer").await;
    let author = seed_user(&app.pool, "rank_lore_elig_author").await;
    let universe = seed_universe(&app.pool, author.user_id, "Lore Elig U").await;

    // Two stories keep the first slots filled if lore were shaped like discovery.
    seed_story(
        &app.pool,
        author.user_id,
        "Slot Story A",
        "short_story",
        Some(universe.id),
        None,
    )
    .await;
    seed_story(
        &app.pool,
        author.user_id,
        "Slot Story B",
        "short_story",
        Some(universe.id),
        None,
    )
    .await;

    let published = seed_lore_entry(
        &app.pool,
        universe.id,
        "character",
        "ada-published",
        "Ada Published",
        "published",
        false,
    )
    .await;
    let draft = seed_lore_entry(
        &app.pool,
        universe.id,
        "place",
        "draft-harbor",
        "Draft Harbor",
        "draft",
        false,
    )
    .await;
    let deleted = seed_lore_entry(
        &app.pool,
        universe.id,
        "faction",
        "gone-guild",
        "Gone Guild",
        "published",
        true,
    )
    .await;
    let non_wave = seed_lore_entry(
        &app.pool,
        universe.id,
        "era",
        "silent-age",
        "Silent Age",
        "published",
        false,
    )
    .await;

    let items = call_get_feed(&app.pool, 30, Some(viewer.user_id)).await;
    let ids = lore_ids(&items);
    assert!(
        ids.contains(&published),
        "published feedable lore must appear as lore_entry"
    );
    assert!(
        !ids.contains(&draft),
        "draft lore must stay out of the candidate pool"
    );
    assert!(
        !ids.contains(&deleted),
        "soft-deleted lore must stay out of the candidate pool"
    );
    assert!(
        !ids.contains(&non_wave),
        "non-wave kinds must stay out of the candidate pool"
    );
    assert!(
        items
            .iter()
            .any(|(id, t, _)| *id == published && t == "lore_entry"),
        "eligible lore is typed lore_entry"
    );
}

#[tokio::test]
async fn lore_entry_can_occupy_the_first_feed_slot() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_lore_slot_viewer").await;
    let author = seed_user(&app.pool, "rank_lore_slot_author").await;
    let universe = seed_universe(&app.pool, author.user_id, "Lore Slot U").await;
    let entry = seed_lore_entry(
        &app.pool,
        universe.id,
        "character",
        "first-slot",
        "First Slot",
        "published",
        false,
    )
    .await;

    let items = call_get_feed(&app.pool, 1, Some(viewer.user_id)).await;
    assert_eq!(items.len(), 1, "a lone lore entry must fill the only slot");
    assert_eq!(items[0].0, entry);
    assert_eq!(items[0].1, "lore_entry");
}

#[tokio::test]
async fn every_v1_feedable_kind_is_eligible() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_lore_wave_viewer").await;
    let author = seed_user(&app.pool, "rank_lore_wave_author").await;
    let universe = seed_universe(&app.pool, author.user_id, "Lore Wave U").await;

    // Glossary v1 wave — independent of the Rust allowlist constant.
    let kinds = [
        "character",
        "side_tale",
        "drama_synopsis",
        "episode",
        "event",
        "creature",
        "place",
        "vehicle",
        "faction",
    ];
    let mut expected = Vec::new();
    for kind in kinds {
        expected.push(
            seed_lore_entry(&app.pool, universe.id, kind, kind, kind, "published", false).await,
        );
    }
    let glossary = seed_lore_entry(
        &app.pool,
        universe.id,
        "glossary_term",
        "not-a-post",
        "Not A Post",
        "published",
        false,
    )
    .await;

    let items = call_get_feed(&app.pool, 30, Some(viewer.user_id)).await;
    let ids = lore_ids(&items);
    for id in &expected {
        assert!(ids.contains(id), "v1 feedable kind must be eligible");
    }
    assert!(!ids.contains(&glossary), "glossary_term stays Codex-only");
    assert_eq!(ids.len(), expected.len());
}

#[tokio::test]
async fn followed_lore_entry_ranks_above_unfollowed_same_age() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_lore_follow_viewer").await;
    let author_a = seed_user(&app.pool, "rank_lore_follow_a").await;
    let author_b = seed_user(&app.pool, "rank_lore_follow_b").await;
    let followed = seed_universe(&app.pool, author_a.user_id, "Followed Lore U").await;
    let other = seed_universe(&app.pool, author_b.user_id, "Other Lore U").await;
    follow_universe(&app.pool, viewer.user_id, followed.id).await;

    let in_followed = seed_lore_entry(
        &app.pool,
        followed.id,
        "place",
        "followed-place",
        "Followed Place",
        "published",
        false,
    )
    .await;
    let in_other = seed_lore_entry(
        &app.pool,
        other.id,
        "place",
        "other-place",
        "Other Place",
        "published",
        false,
    )
    .await;
    set_lore_age(&app.pool, in_followed, 2.0).await;
    set_lore_age(&app.pool, in_other, 2.0).await;

    let items = call_get_feed(&app.pool, 10, Some(viewer.user_id)).await;
    let ids = lore_ids(&items);
    let pos_followed = ids.iter().position(|id| *id == in_followed);
    let pos_other = ids.iter().position(|id| *id == in_other);
    assert!(pos_followed.is_some() && pos_other.is_some());
    assert!(
        pos_followed.unwrap() < pos_other.unwrap(),
        "followed lore should rank above unfollowed lore of the same age"
    );
}

#[tokio::test]
async fn own_lore_entry_ranks_below_peer_same_age() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_lore_own_viewer").await;
    let peer = seed_user(&app.pool, "rank_lore_own_peer").await;
    let own_u = seed_universe(&app.pool, viewer.user_id, "Own Lore U").await;
    let peer_u = seed_universe(&app.pool, peer.user_id, "Peer Lore U").await;

    let own_entry = seed_lore_entry(
        &app.pool,
        own_u.id,
        "creature",
        "my-beast",
        "My Beast",
        "published",
        false,
    )
    .await;
    let peer_entry = seed_lore_entry(
        &app.pool,
        peer_u.id,
        "creature",
        "peer-beast",
        "Peer Beast",
        "published",
        false,
    )
    .await;
    set_lore_age(&app.pool, own_entry, 1.0).await;
    set_lore_age(&app.pool, peer_entry, 1.0).await;

    let items = call_get_feed(&app.pool, 10, Some(viewer.user_id)).await;
    let ids = lore_ids(&items);
    let pos_own = ids.iter().position(|id| *id == own_entry);
    let pos_peer = ids.iter().position(|id| *id == peer_entry);
    assert!(pos_own.is_some() && pos_peer.is_some());
    assert!(
        pos_peer.unwrap() < pos_own.unwrap(),
        "own lore should rank below a peer lore entry of the same age"
    );
}

#[tokio::test]
async fn repeated_delivery_demotes_lore_entry() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_lore_seen_viewer").await;
    let author_a = seed_user(&app.pool, "rank_lore_seen_a").await;
    let author_b = seed_user(&app.pool, "rank_lore_seen_b").await;
    let seen_u = seed_universe(&app.pool, author_a.user_id, "Seen Lore U").await;
    let fresh_u = seed_universe(&app.pool, author_b.user_id, "Fresh Lore U").await;

    let seen = seed_lore_entry(
        &app.pool,
        seen_u.id,
        "vehicle",
        "seen-ship",
        "Seen Ship",
        "published",
        false,
    )
    .await;
    let fresh = seed_lore_entry(
        &app.pool,
        fresh_u.id,
        "vehicle",
        "fresh-ship",
        "Fresh Ship",
        "published",
        false,
    )
    .await;
    set_lore_age(&app.pool, seen, 2.0).await;
    set_lore_age(&app.pool, fresh, 2.0).await;
    seed_delivery(&app.pool, viewer.user_id, "lore_entry", seen, 8).await;

    let items = call_get_feed(&app.pool, 10, Some(viewer.user_id)).await;
    let ids = lore_ids(&items);
    let pos_seen = ids.iter().position(|id| *id == seen);
    let pos_fresh = ids.iter().position(|id| *id == fresh);
    assert!(pos_seen.is_some() && pos_fresh.is_some());
    assert!(
        pos_fresh.unwrap() < pos_seen.unwrap(),
        "a repeatedly delivered lore entry should rank below an unseen peer"
    );
}

#[tokio::test]
async fn lore_entry_score_stays_with_story_not_discovery_tier() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_lore_tier_viewer").await;
    let story_author = seed_user(&app.pool, "rank_lore_tier_story").await;
    let lore_author = seed_user(&app.pool, "rank_lore_tier_lore").await;
    let story_u = seed_universe(&app.pool, story_author.user_id, "Tier Story U").await;
    let lore_u = seed_universe(&app.pool, lore_author.user_id, "Tier Lore U").await;

    let story = seed_story(
        &app.pool,
        story_author.user_id,
        "Peer Story",
        "short_story",
        Some(story_u.id),
        None,
    )
    .await;
    let entry = seed_lore_entry(
        &app.pool,
        lore_u.id,
        "event",
        "peer-event",
        "Peer Event",
        "published",
        false,
    )
    .await;
    set_story_age(&app.pool, story.id, 3.0).await;
    set_lore_age(&app.pool, entry, 3.0).await;

    let items = call_get_feed(&app.pool, 10, Some(viewer.user_id)).await;
    let story_score = items
        .iter()
        .find(|(id, t, _)| *id == story.id && t == "story")
        .map(|(_, _, score)| *score);
    let lore_score = items
        .iter()
        .find(|(id, t, _)| *id == entry && t == "lore_entry")
        .map(|(_, _, score)| *score);
    let (Some(story_score), Some(lore_score)) = (story_score, lore_score) else {
        panic!("story and lore_entry must both be ranked");
    };
    let delta = (story_score - lore_score).abs();
    assert!(
        delta < 0.08,
        "lore score {lore_score} should stay within daily jitter of story score {story_score}, not an arc/universe tier"
    );
}

#[tokio::test]
async fn authenticated_feed_records_lore_entry_delivery() {
    let Some(app) = setup_app().await else { return };
    let author = seed_user(&app.pool, "rank_lore_del_author").await;
    let viewer = seed_user(&app.pool, "rank_lore_del_viewer").await;
    let universe = seed_universe(&app.pool, author.user_id, "Lore Del U").await;
    let entry = seed_lore_entry(
        &app.pool,
        universe.id,
        "faction",
        "logged-faction",
        "Logged Faction",
        "published",
        false,
    )
    .await;
    let token = app.register_user(&viewer);

    let response = app.get("/feed?limit=5", Some(&token)).await;
    assert_status(&response, StatusCode::OK);

    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)::bigint
        FROM feed_deliveries
        WHERE user_id = $1 AND item_type = 'lore_entry' AND item_id = $2
        "#,
    )
    .bind(viewer.user_id)
    .bind(entry)
    .fetch_one(&app.pool)
    .await
    .expect("count lore deliveries");
    assert_eq!(
        count.0, 1,
        "served lore_entry should be logged in feed_deliveries"
    );
}

#[tokio::test]
async fn lore_entry_likes_beat_small_age_gap() {
    let Some(app) = setup_app().await else { return };
    let viewer = seed_user(&app.pool, "rank_lore_eng_viewer").await;
    let author = seed_user(&app.pool, "rank_lore_eng_author").await;
    let likers: Vec<_> = {
        let mut v = Vec::new();
        for i in 0..12 {
            v.push(seed_user(&app.pool, &format!("rank_lore_eng_liker_{i}")).await);
        }
        v
    };

    let universe = seed_universe(&app.pool, author.user_id, "Lore Eng U").await;
    let popular = seed_lore_entry(
        &app.pool,
        universe.id,
        "character",
        "popular-mira",
        "Popular Mira",
        "published",
        false,
    )
    .await;
    let fresh = seed_lore_entry(
        &app.pool,
        universe.id,
        "place",
        "quiet-dock",
        "Quiet Dock",
        "published",
        false,
    )
    .await;

    // Popular is 4h older; lore likes should still win, same gap stories use.
    set_lore_age(&app.pool, popular, 5.0).await;
    set_lore_age(&app.pool, fresh, 1.0).await;
    for liker in &likers {
        like_lore_entry(&app.pool, liker.user_id, popular).await;
    }

    let items = call_get_feed(&app.pool, 20, Some(viewer.user_id)).await;
    let ids = lore_ids(&items);
    let pos_popular = ids.iter().position(|id| *id == popular);
    let pos_fresh = ids.iter().position(|id| *id == fresh);
    assert!(pos_popular.is_some() && pos_fresh.is_some());
    assert!(
        pos_popular.unwrap() < pos_fresh.unwrap(),
        "liked lore_entry should beat a slightly fresher quiet lore_entry"
    );
}
