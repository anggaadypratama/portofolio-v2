use crate::domain::person::FILE_LOC_PROFILE;
use crate::models::Profile as ProfileModel;
use crate::models::User;
use crate::support::file::build_file_name;
use laravel::http::UploadedFile;

use laravel::model::{create, update};
use laravel::storage;

pub struct ProfileInput {
    pub headline: String,
    pub about: String,
    pub location: String,
    pub avatar: Option<UploadedFile>,
}

pub async fn execute(user: &User, input: ProfileInput) -> laravel::Result<()> {
    let existing = ProfileModel::query()
        .filter(ProfileModel::deleted_at.is_null() & ProfileModel::user_id.eq(user.id))
        .first()
        .await?;

    let Some(avatar_picture) = input.avatar.as_ref() else {
        return match existing {
            Some(mut profile) => update!(profile {
                headline: input.headline,
                about: input.about,
                location: input.location,
            })
            .await
            .map(|_| ()),
            None => create!(ProfileModel {
                user,
                headline: input.headline,
                about: input.about,
                location: input.location,
                avatar_url: String::new(),
                avatar_path: None,
            })
            .await
            .map(|_| ()),
        };
    };

    let old_avatar_path = existing.as_ref().and_then(|profile| profile.avatar_path.clone());
    let file_loc = format!("files/{FILE_LOC_PROFILE}");

    let filename = build_file_name(user, avatar_picture, |data| data.name.clone());

    let avatar_path = avatar_picture.store_as(file_loc, filename).disk("s3").await?;

    let saved = async {
        let avatar_url = storage::disk("s3")?.url(&avatar_path).await?;

        match existing {
            Some(mut profile) => update!(profile {
                headline: input.headline,
                about: input.about,
                location: input.location,
                avatar_url,
                avatar_path: Some(avatar_path.clone()),
            })
            .await
            .map(|_| ()),
            None => create!(ProfileModel {
                user,
                headline: input.headline,
                about: input.about,
                location: input.location,
                avatar_url,
                avatar_path: Some(avatar_path.clone()),
            })
            .await
            .map(|_| ()),
        }
    }
    .await;

    if let Err(error) = saved {
        let _ = storage::disk("s3")?.delete(&avatar_path).await;
        return Err(error);
    }

    if let Some(old_avatar_path) = old_avatar_path
        && old_avatar_path != avatar_path
    {
        let _ = storage::disk("s3")?.delete(&old_avatar_path).await;
    }

    Ok(())
}
