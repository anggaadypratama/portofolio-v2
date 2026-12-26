use crate::models::ProjectLink as ProjectLinkModel;
use laravel::model::update;

pub async fn execute(mut project_link: ProjectLinkModel) -> laravel::Result<()> {
    update!(project_link {
        deleted_at: laravel::now()
    })
    .await
    .map(|_| ())
}
