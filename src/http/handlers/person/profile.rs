use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::person::profile_update;
use crate::models::{Profile as ProfileModel, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileInput {
    #[validate(required, max_length(255))]
    headline: String,
    #[validate(required)]
    about: String,
    #[validate(required, max_length(255))]
    location: String,
    #[validate(url, max_length(2048))]
    avatar_url: Option<String>,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let profile = ProfileModel::query()
        .filter(ProfileModel::deleted_at.is_null() & ProfileModel::user_id.eq(user.id))
        .first()
        .await?;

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
            avatar_url: form.avatar_url,
        },
    )
    .await?;

    inertia::flash("toast", "Profil berhasil disimpan.")?;

    Ok(redirect!(crate::http::handlers::person::profile::edit))
}
