use crate::models::Project as ProjectModel;

pub async fn execute() -> laravel::Result<Vec<ProjectModel>> {
    ProjectModel::query()
        .filter(ProjectModel::deleted_at.is_null())
        .order_by(ProjectModel::is_featured.desc())
        .order_by(ProjectModel::start_date.desc())
        .get()
        .await
}
