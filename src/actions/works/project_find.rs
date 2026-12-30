use laravel::model::Relation;
use laravel::str::Uuid;

use crate::models::{
    Project as ProjectModel, ProjectImage as ProjectImageModel, ProjectLink as ProjectLinkModel, Tool,
};

pub async fn execute(project_id: Uuid) -> laravel::Result<ProjectModel> {
    ProjectModel::query()
        .filter(ProjectModel::id.eq(project_id))
        .filter(ProjectModel::deleted_at.is_null())
        .with((
            ProjectModel::tools.query(|tools| tools.filter(Tool::deleted_at.is_null()).order_by(Tool::name.asc())),
            ProjectModel::links.query(|links| {
                links
                    .filter(ProjectLinkModel::deleted_at.is_null())
                    .order_by(ProjectLinkModel::created_at.asc())
            }),
            ProjectModel::images.query(|images| {
                images
                    .filter(ProjectImageModel::deleted_at.is_null())
                    .order_by(ProjectImageModel::display_order.asc())
                    .order_by(ProjectImageModel::created_at.asc())
            }),
        ))
        .first_or_fail()
        .await
}
