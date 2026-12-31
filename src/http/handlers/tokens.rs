use laravel::auth::PersonalAccessToken;
use laravel::config::Section;
use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::config::services::Bootstrap;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct BootstrapToken {
    #[validate(required, max_length(255))]
    pub label: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreToken {
    #[validate(required, max_length(255))]
    pub label: String,
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    a.iter().zip(b).fold(0u8, |diff, (x, y)| diff | (x ^ y)) == 0
}

pub async fn bootstrap_store(
    bootstrap: Section<Bootstrap>,
    input: ValidRequest<BootstrapToken>,
) -> laravel::Result<Json<Value>> {
    let (form, request) = input.into_parts();

    let Some(expected) = bootstrap.key.as_deref() else {
        laravel::abort!(503, "Bootstrap token issuance is not configured.");
    };

    let Some(provided) = request.header("x-bootstrap-key") else {
        laravel::abort!(401, "The x-bootstrap-key header is required.");
    };

    if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        laravel::abort!(401, "The provided bootstrap key is invalid.");
    }

    let email = bootstrap
        .user_email
        .clone()
        .unwrap_or_else(|| "utopia@example.com".to_string());

    let user = match User::query().filter(User::email.eq(email.as_str())).first().await? {
        Some(user) => user,
        None => {
            create!(User::factory() {
                name: "Utopia",
                email: email.clone(),
                password: laravel::str::password(24),
            })
            .await?
        }
    };

    if !PersonalAccessToken::of(&user).await?.is_empty() {
        laravel::abort!(409, "Bootstrap token issuance has already been used.");
    }

    let token = PersonalAccessToken::create(&user, &form.label).await?;

    Ok(Json(json!({
        "data": {
            "id": token.token().id,
            "label": token.token().name.clone(),
            "token": token.plain_text(),
            "status": "Active",
            "created_at": token.token().created_at.clone(),
        }
    })))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreToken>,
) -> laravel::Result<Json<Value>> {
    let token = PersonalAccessToken::create(&user, &input.label).await?;

    Ok(Json(json!({
        "data": {
            "id": token.token().id,
            "label": token.token().name.clone(),
            "token": token.plain_text(),
            "status": "Active",
            "created_at": token.token().created_at.clone(),
        }
    })))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<NoContent> {
    let token = PersonalAccessToken::find(&user, id).await?.or_abort(404)?;

    token.revoke().await?;

    Ok(NoContent)
}
