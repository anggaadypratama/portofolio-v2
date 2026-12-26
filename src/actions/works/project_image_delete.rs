use crate::models::ProjectImage as ProjectImageModel;
use laravel::model::update;

pub async fn execute(mut project_image: ProjectImageModel) -> laravel::Result<()> {
    update!(project_image {
        deleted_at: laravel::now()
    })
    .await
    .map(|_| ())
}
