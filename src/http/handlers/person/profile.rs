use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::person::{profile_find, profile_update};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileInput {
    #[validate(required, max_length(255))]
    headline: String,
    #[validate(required)]
    about: String,
    #[validate(required, max_length(255))]
    location: String,
    #[validate(image, max_kilobytes(2048))]
    avatar: Option<UploadedFile>,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let profile = profile_find::execute(&user).await?;

    Ok(inertia::render(
        "admin/Profile",
        props! {
            profile => profile,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ProfileInput>,
) -> laravel::Result<Redirect> {
    profile_update::execute(
        &user,
        profile_update::ProfileInput {
            headline: form.headline,
            about: form.about,
            location: form.location,
            avatar: form.avatar,
        },
    )
    .await?;

    inertia::flash("toast", "Profil berhasil disimpan.")?;

    Ok(redirect!(crate::http::handlers::person::profile::edit))
}
