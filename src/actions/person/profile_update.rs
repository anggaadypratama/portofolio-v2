use crate::models::Profile as ProfileModel;
use crate::models::User;
use laravel::model::{create, update};

pub struct ProfileInput {
    pub headline: String,
    pub about: String,
    pub location: String,
    pub avatar_url: Option<String>,
}

pub async fn execute(user: &User, input: ProfileInput) -> laravel::Result<()> {
    let existing = ProfileModel::query()
        .filter(ProfileModel::deleted_at.is_null() & ProfileModel::user_id.eq(user.id))
        .first()
        .await?;

    let avatar_url = input.avatar_url.unwrap_or_default();

    if let Some(mut profile) = existing {
        update!(profile {
            headline: input.headline,
            about: input.about,
            location: input.location,
            avatar_url,
        })
        .await?;
    } else {
        create!(ProfileModel {
            user,
            headline: input.headline,
            about: input.about,
            location: input.location,
            avatar_url,
        })
        .await?;
    }

    Ok(())
}
