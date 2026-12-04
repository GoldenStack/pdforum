use axum::{
    extract::Path,
    response::{IntoResponse, Redirect},
    Extension,
};
use serde::Serialize;
use tower_sessions::Session;

use crate::{database, render::PDF, routes::State, Context};

use super::{Auth, Page, Return, AUTH, COMMON_STR, KEYBOARD_STR};

const PUBLISH_STR: &str = include_str!("../../templates/publish.typ");

static PUBLISH: Page = Page::new(|| {
    PDF::make(
        "publish.typ",
        [
            ("publish.typ", PUBLISH_STR),
            ("common.typ", COMMON_STR),
            ("keyboard.typ", KEYBOARD_STR),
        ],
    )
});

const PUBLISHING: &str = "publish";

#[derive(Serialize)]
struct PublishData {
    state: State,
    content: String,
}

pub async fn publish(
    ctx: Extension<Context>,
    session: Session,
    Path(suffix): Path<String>,
) -> Return {
    let mut publish = session
        .get::<String>(PUBLISHING)
        .await
        .map(Option::unwrap_or_default)?;

    let Ok(Some(auth)) = session.get::<Auth>(AUTH).await else {
        return Ok(Redirect::temporary("/login").into_response());
    };

    if suffix == "next" && !publish.is_empty() {
        let id = database::publish(&ctx.db, auth.id, publish.as_str()).await?;

        session.remove::<String>(PUBLISHING).await?;
        return Ok(Redirect::temporary(&format!("{}/post/{id}", ctx.base_url)).into_response());
    } else if suffix.len() == 1 {
        publish.push_str(suffix.as_str());
    } else {
        publish = String::default();
    }

    session.insert(PUBLISHING, &publish).await?;

    PUBLISH.render_into(&PublishData {
        state: State {
            url: ctx.base_url,
            auth: Some(auth),
        },
        content: publish,
    })
}

pub async fn publish_empty(ctx: Extension<Context>, session: Session) -> Return {
    publish(ctx, session, Path(String::new())).await
}
