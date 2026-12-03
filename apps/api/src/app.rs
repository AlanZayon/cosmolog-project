use axum::{
    extract::DefaultBodyLimit,
    http::{header, HeaderName, Method},
    middleware,
    routing::{delete, get, patch, post, put},
    Router,
};
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::config::Config;
use crate::domain::limits::MAX_UPLOAD_BYTES;
use crate::middleware::{rate_limit, request_context, security_headers};
use crate::routes::{
    activity_notifications, arcs, auth, codex, db, feed, health, library, lore_entry_likes,
    notifications, profiles, storage, stories, story_content, universes,
};
use crate::state::AppState;

fn is_production() -> bool {
    std::env::var("APP_ENV")
        .map(|value| value.eq_ignore_ascii_case("production"))
        .unwrap_or(false)
}

pub fn router(state: AppState, config: &Config) -> Router {
    let origin = config
        .cors_allowed_origin
        .parse::<axum::http::HeaderValue>()
        .expect("CORS_ALLOWED_ORIGIN must be a valid origin URL");

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(origin))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
            HeaderName::from_static(request_context::REQUEST_ID_HEADER),
        ])
        .expose_headers([HeaderName::from_static(request_context::REQUEST_ID_HEADER)]);

    let auth_routes = Router::new()
        .route("/auth/sign-in", post(auth::sign_in))
        .route("/auth/sign-up", post(auth::sign_up))
        .route("/auth/refresh", post(auth::refresh))
        .route("/auth/oauth/exchange", post(auth::oauth_exchange))
        .route("/auth/confirm-email", post(auth::confirm_email))
        .route("/auth/forgot-password", post(auth::forgot_password))
        .route("/auth/reset-password", post(auth::reset_password))
        .layer(middleware::from_fn(rate_limit::auth_rate_limit));

    let mut api = Router::new()
        .route("/health", get(health::health))
        .merge(auth_routes)
        .route("/auth/sign-out", post(auth::sign_out))
        .route("/auth/me", get(auth::me))
        .route("/feed", get(feed::list))
        .route(
            "/storage/upload",
            post(storage::upload).layer(DefaultBodyLimit::max(MAX_UPLOAD_BYTES)),
        )
        .route("/profiles/me", get(profiles::me).patch(profiles::update_me))
        .route("/profiles/batch", get(profiles::batch))
        .route("/profiles/search", get(profiles::search))
        .route("/profiles/user/{user_id}", get(profiles::by_user_id))
        .route("/profiles/{username}", get(profiles::by_username))
        .route(
            "/profiles/{username}/notification-subscription",
            get(notifications::profile_subscription_status)
                .post(notifications::subscribe_profile)
                .delete(notifications::unsubscribe_profile),
        )
        .route(
            "/profiles/{username}/stories",
            get(profiles::stories_by_username),
        )
        .route(
            "/profiles/{username}/universes",
            get(profiles::universes_by_username),
        )
        .route("/stories", post(stories::create))
        .route("/stories/search", get(stories::search))
        .route("/stories/me", get(stories::list_mine))
        .route(
            "/stories/{id}",
            get(stories::by_id).patch(story_content::update_story),
        )
        .route(
            "/stories/{id}/chapters",
            get(story_content::list_chapters).post(story_content::create_chapter),
        )
        .route(
            "/stories/{id}/chapters/count",
            get(story_content::chapter_count),
        )
        .route(
            "/stories/{id}/chapters/by-number",
            get(story_content::chapter_by_number),
        )
        .route(
            "/stories/{story_id}/chapters/{chapter_id}",
            patch(story_content::update_chapter),
        )
        .route(
            "/stories/{id}/comic-pages",
            get(story_content::list_comic_pages).put(story_content::replace_comic_pages),
        )
        .route(
            "/stories/{id}/comic-pages/append",
            post(story_content::insert_comic_page),
        )
        .route(
            "/stories/{id}/blocks",
            get(story_content::list_blocks).put(story_content::replace_blocks),
        )
        .route(
            "/stories/{id}/comments",
            get(story_content::list_comments).post(story_content::create_comment),
        )
        .route(
            "/stories/{story_id}/comments/{comment_id}/like",
            get(story_content::comment_like_status).post(story_content::toggle_comment_like),
        )
        .route(
            "/stories/{id}/like",
            get(story_content::like_status).post(story_content::toggle_like),
        )
        .route("/stories/{id}/library-status", get(library::library_status))
        .route("/library/liked-stories", get(library::liked_stories))
        .route(
            "/library/collections/search",
            get(library::search_collections),
        )
        .route(
            "/library/collections",
            get(library::list_collections).post(library::create_collection),
        )
        .route(
            "/library/collections/{id}/save",
            post(library::save_collection).delete(library::unsave_collection),
        )
        .route(
            "/library/collections/{id}/save-status",
            get(library::collection_save_status),
        )
        .route(
            "/library/collections/{id}",
            get(library::get_collection)
                .patch(library::update_collection)
                .delete(library::delete_collection),
        )
        .route(
            "/library/collections/{id}/stories",
            get(library::list_collection_stories),
        )
        .route(
            "/library/collections/{id}/stories/order",
            axum::routing::put(library::reorder_collection_stories),
        )
        .route(
            "/library/collections/{collection_id}/stories/{story_id}",
            post(library::add_story).delete(library::remove_story),
        )
        .route("/universes", post(universes::create))
        .route("/universes/me", get(universes::list_mine))
        .route(
            "/universes/{id}",
            get(universes::by_id).patch(universes::update),
        )
        .route(
            "/universes/{id}/follow",
            get(universes::follow_status)
                .post(universes::follow)
                .delete(universes::unfollow),
        )
        .route(
            "/universes/{id}/notification-subscription",
            get(notifications::universe_subscription_status)
                .post(notifications::subscribe_universe)
                .delete(notifications::unsubscribe_universe),
        )
        .route(
            "/universes/{id}/arcs",
            get(universes::arcs).post(arcs::create_for_universe),
        )
        .route("/universes/{id}/stories", get(universes::stories))
        .route(
            "/universes/{id}/codex/entries",
            get(codex::list_entries).post(codex::create_entry),
        )
        .route(
            "/universes/{universe_id}/codex/entries/by-slug/{slug}",
            get(codex::get_entry_by_slug),
        )
        .route(
            "/universes/{id}/codex/relations",
            get(codex::list_relations).post(codex::create_relation),
        )
        .route(
            "/universes/{id}/codex/timeline",
            get(codex::list_timeline).post(codex::create_timeline_event),
        )
        .route(
            "/universes/{id}/codex/maps",
            get(codex::list_maps).post(codex::create_map),
        )
        .route(
            "/universes/{id}/codex/gallery",
            get(codex::list_gallery_collections).post(codex::create_gallery_collection),
        )
        .route(
            "/universes/{id}/codex/toc",
            get(codex::list_toc).put(codex::replace_toc),
        )
        .route(
            "/universes/{id}/codex/export.md",
            get(codex::export_markdown),
        )
        .route(
            "/codex/entries/{id}",
            get(codex::get_entry)
                .patch(codex::patch_entry)
                .delete(codex::delete_entry),
        )
        .route(
            "/codex/entries/{id}/like",
            get(lore_entry_likes::like_status).post(lore_entry_likes::toggle_like),
        )
        .route(
            "/codex/entries/{id}/blocks",
            get(codex::list_blocks).put(codex::replace_blocks),
        )
        .route(
            "/codex/entries/{id}/appearances",
            get(codex::list_appearances).post(codex::create_appearance),
        )
        .route("/codex/relations/{id}", delete(codex::delete_relation))
        .route(
            "/codex/timeline/{id}",
            get(codex::get_timeline_event)
                .patch(codex::patch_timeline_event)
                .delete(codex::delete_timeline_event),
        )
        .route("/codex/appearances/{id}", delete(codex::delete_appearance))
        .route(
            "/arcs/{id}/lore-links",
            get(codex::list_arc_lore_links).post(codex::create_arc_lore_link),
        )
        .route(
            "/arcs/{arc_id}/lore-links/{entry_id}",
            delete(codex::delete_arc_lore_link),
        )
        .route(
            "/codex/maps/{id}",
            get(codex::get_map)
                .patch(codex::patch_map)
                .delete(codex::delete_map),
        )
        .route(
            "/codex/maps/{id}/pins",
            get(codex::list_map_pins).put(codex::replace_map_pins),
        )
        .route(
            "/codex/gallery/{id}",
            get(codex::get_gallery_collection)
                .patch(codex::patch_gallery_collection)
                .delete(codex::delete_gallery_collection),
        )
        .route(
            "/codex/gallery/{id}/assets",
            get(codex::list_gallery_assets).put(codex::replace_gallery_assets),
        )
        .route(
            "/arcs/{id}",
            get(arcs::by_id).patch(arcs::update).delete(arcs::delete),
        )
        .route("/arcs/{id}/stories", get(arcs::stories))
        .route("/notifications/stream", get(notifications::stream))
        .route(
            "/notifications/subscriptions",
            get(notifications::list_subscriptions),
        )
        .route("/notifications", get(notifications::list))
        .route(
            "/notifications/unread-count",
            get(notifications::unread_count),
        )
        .route(
            "/notifications/read-all",
            post(notifications::mark_all_read),
        )
        .route("/notifications/{id}/consume", post(notifications::consume))
        .route(
            "/activity-notifications/stream",
            get(activity_notifications::stream),
        )
        .route("/activity-notifications", get(activity_notifications::list))
        .route(
            "/activity-notifications/unread-count",
            get(activity_notifications::unread_count),
        )
        .route(
            "/activity-notifications/read-all",
            post(activity_notifications::mark_all_read),
        )
        .route(
            "/activity-notifications/{id}/read",
            post(activity_notifications::mark_read),
        );

    if !is_production() {
        api = api.route("/db/ping", get(db::ping));
    }

    security_headers::apply(
        api.layer(DefaultBodyLimit::max(2 * 1024 * 1024))
            .layer(middleware::from_fn(request_context::middleware))
            .layer(cors)
            .with_state(state),
    )
}
