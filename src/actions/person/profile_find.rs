use crate::models::{Profile as ProfileModel, User};

pub async fn execute(user: &User) -> laravel::Result<Option<ProfileModel>> {
    ProfileModel::query()
        .filter(ProfileModel::deleted_at.is_null() & ProfileModel::user_id.eq(user.id))
        .first()
        .await
}
