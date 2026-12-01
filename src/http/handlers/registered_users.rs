use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::welcome;
use crate::models::User;

#[laravel::input(fills = User)]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth", props! { mode => "register" })
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let user = match laravel::model::create!(User { ..form }).await {
        Ok(user) => user,
        Err(error) if laravel::db::is_unique_violation(&error) => {
            invalid!(email => "This email address is already registered.");
        }
        Err(error) => return Err(error),
    };
    auth.login(&user).await?;

    Ok(redirect!(welcome::show))
}
