use laravel::str::Uuid;

use crate::models::Experience as ExperienceModel;

pub async fn execute(id: Uuid) -> laravel::Result<ExperienceModel> {
    ExperienceModel::query()
        .filter(ExperienceModel::id.eq(id))
        .filter(ExperienceModel::deleted_at.is_null())
        .first_or_fail()
        .await
}
