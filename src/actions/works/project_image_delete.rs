use crate::models::ProjectImage as ProjectImageModel;
use laravel::model::update;
use laravel::storage;

pub async fn execute(mut project_image: ProjectImageModel) -> laravel::Result<()> {
    update!(project_image {
        deleted_at: laravel::now()
    })
    .await?;

    if let Some(image_path) = project_image.image_path.as_deref() {
        let _ = storage::disk("s3")?.delete(image_path).await;
    }

    Ok(())
}
