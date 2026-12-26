use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::auth::login;
use crate::domain::auth::Credentials;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone, form = "login")]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show() -> Page {
    head::merge(
        Head::new()
            .title("Masuk")
            .description("Masuk ke area administrasi portofolio."),
    );
    inertia::render("auth/login", props! {})
}

pub async fn store(auth: Auth<User>, input: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let ip = input.request().ip();
    let (form, _) = input.into_parts();
    let credentials = Credentials::new(form.email, form.password, form.remember);

    login::execute(auth, &credentials, ip).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
