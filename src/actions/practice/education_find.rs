use laravel::str::Uuid;

use crate::models::Education as EducationModel;

pub async fn execute(id: Uuid) -> laravel::Result<EducationModel> {
    EducationModel::query()
        .filter(EducationModel::id.eq(id))
        .filter(EducationModel::deleted_at.is_null())
        .first_or_fail()
        .await
}
