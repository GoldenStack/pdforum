use axum::{
    extract::Path,
    response::{IntoResponse, Redirect},
    Extension,
};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;

use crate::{Context, database, render::PDF, routes::State};

use super::{Auth, Page, Return, AUTH, COMMON_STR, KEYBOARD_STR};

const CREDENTIALS_STR: &str = include_str!("../../templates/credentials.typ");

static CREDENTIALS: Page = Page::new(|| {
    PDF::make(
        "credentials.typ",
        [
            ("credentials.typ", CREDENTIALS_STR),
            ("common.typ", COMMON_STR),
            ("keyboard.typ", KEYBOARD_STR),
        ],
    )
});

const REGISTRATION: &str = "register";
const LOGIN: &str = "login";

#[derive(Debug, Default, Deserialize, Serialize)]
struct Credentials {
    field: CredentialsField,
    username: String,
    password: String,
}

#[derive(Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
enum CredentialsField {
    #[default]
    Username,
    Password,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum CredentialsType {
    Register,
    Login,
}

#[derive(Serialize)]
struct CredsData {
    state: State,
    r#type: CredentialsType,
    creds: Credentials,
}

impl Credentials {
    fn next(&mut self) -> bool {
        if self.field == CredentialsField::Username {
            self.field = CredentialsField::Password;
            true
        } else {
            false
        }
    }

    fn field_mut(&mut self) -> &mut String {
        match self.field {
            CredentialsField::Username => &mut self.username,
            CredentialsField::Password => &mut self.password,
        }
    }
}

pub async fn register(
    ctx: Extension<Context>,
    session: Session,
    Path(suffix): Path<String>,
) -> Return {
    let mut register = session
        .get::<Credentials>(REGISTRATION)
        .await
        .map(Option::unwrap_or_default)?;

    if suffix == "next" {
        if !register.next() {
            match database::register(&ctx.db, &register.username, &register.password).await? {
                Some(id) => {
                    let register = session
                        .remove::<Credentials>(REGISTRATION)
                        .await
                        .map(Option::unwrap_or_default)?;

                    session
                        .insert(
                            AUTH,
                            Auth {
                                id,
                                username: register.username,
                            },
                        )
                        .await?;
                    return Ok(Redirect::temporary("/").into_response());
                }
                None => {
                    todo!()
                }
            }
        }
    } else if suffix.len() == 1 {
        register.field_mut().push_str(suffix.as_str());
    } else {
        register = Credentials::default();
    }

    session.insert(REGISTRATION, &register).await?;

    CREDENTIALS.render_into(&CredsData {
        state: State{
            url: ctx.base_url,
            auth: None,
        },
        r#type: CredentialsType::Register,
        creds: register,
    })
}

pub async fn register_empty(ctx: Extension<Context>, session: Session) -> Return {
    register(ctx, session, Path(String::new())).await
}

pub async fn login(
    ctx: Extension<Context>,
    session: Session,
    Path(suffix): Path<String>,
) -> Return {
    let mut register = session
        .get::<Credentials>(LOGIN)
        .await
        .map(Option::unwrap_or_default)?;

    if suffix == "next" {
        if !register.next() {
            match database::login(&ctx.db, &register.username, &register.password).await? {
                Some(id) => {
                    let register = session
                        .remove::<Credentials>(LOGIN)
                        .await
                        .map(Option::unwrap_or_default)?;

                    session
                        .insert(
                            AUTH,
                            Auth {
                                id,
                                username: register.username,
                            },
                        )
                        .await
                        .unwrap();
                    return Ok(Redirect::temporary("/").into_response());
                }
                None => {
                    todo!()
                }
            }
        }
    } else if suffix.len() == 1 {
        register.field_mut().push_str(suffix.as_str());
    } else {
        register = Credentials::default();
    }

    session.insert(LOGIN, &register).await?;

    CREDENTIALS.render_into(&CredsData {
        state: State{
            url: ctx.base_url,
            auth: None,
        },
        r#type: CredentialsType::Login,
        creds: register,
    })
}

pub async fn login_empty(ctx: Extension<Context>, session: Session) -> Return {
    login(ctx, session, Path(String::new())).await
}

pub async fn logout(session: Session) -> Return {
    session.remove::<Auth>(AUTH).await?;

    Ok(Redirect::temporary("/").into_response())
}