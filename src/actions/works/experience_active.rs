use crate::models::Experience as ExperienceModel;

pub async fn execute() -> laravel::Result<Vec<ExperienceModel>> {
    ExperienceModel::query()
        .filter(ExperienceModel::deleted_at.is_null())
        .order_by(ExperienceModel::start_date.desc())
        .get()
        .await
}
