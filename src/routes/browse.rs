use axum::Extension;
use serde::Serialize;
use tower_sessions::Session;

use crate::{Context, database, render::PDF, routes::{Post, State}};

use super::{Auth, Page, Return, AUTH, COMMENT_SVG, COMMON_STR, FILLED_HEART_SVG, HEART_SVG};

const BROWSE_STR: &str = include_str!("../../templates/browse.typ");

static BROWSE: Page = Page::new(|| {
    PDF::make(
        "browse.typ",
        [
            ("svg/heart.svg", HEART_SVG),
            ("svg/filled-heart.svg", FILLED_HEART_SVG),
            ("svg/comment.svg", COMMENT_SVG),
            ("browse.typ", BROWSE_STR),
            ("common.typ", COMMON_STR)
        ],
    )
});

#[derive(Serialize)]
struct BrowseData {
    state: State,
    posts: Vec<Post>,
}

pub async fn browse(ctx: Extension<Context>, session: Session) -> Return {
    let auth = session.get::<Auth>(AUTH).await?;

    let posts = database::browse(&ctx.db, auth.as_ref().map(|auth| auth.id)).await?;
    
    BROWSE.render_into(&BrowseData {
        state: State{
            url: ctx.base_url,
            auth: auth
        },
        posts: posts
    })
}
