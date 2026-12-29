use crate::models::Education as EducationModel;

pub async fn execute() -> laravel::Result<Vec<EducationModel>> {
    EducationModel::query()
        .filter(EducationModel::deleted_at.is_null())
        .order_by(EducationModel::start_date.desc())
        .get()
        .await
}
