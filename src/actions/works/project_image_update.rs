use crate::domain::works::FILE_LOC_PROJECT_IMAGE;
use crate::models::ProjectImage as ProjectImageModel;
use crate::support::file::build_file_name;
use laravel::model::update;
use laravel::storage;

use super::project_image_store::{ProjectImageInput, clear_covers};

pub async fn execute(mut project_image: ProjectImageModel, input: ProjectImageInput) -> laravel::Result<()> {
    let Some(image) = input.image.as_ref() else {
        if input.is_cover {
            clear_covers(project_image.project_id, Some(project_image.id)).await?;
        }

        return update!(project_image {
            caption: input.caption,
            is_cover: input.is_cover,
            display_order: input.display_order,
        })
        .await
        .map(|_| ());
    };

    let old_image_path = project_image.image_path.clone();
    let file_loc = format!("files/{FILE_LOC_PROJECT_IMAGE}");
    let filename = build_file_name(project_image.project_id, image, |id| id.to_string());
    let image_path = image.store_as(file_loc, filename).disk("s3").await?;

    let saved = async {
        let image_url = storage::disk("s3")?.url(&image_path).await?;

        if input.is_cover {
            clear_covers(project_image.project_id, Some(project_image.id)).await?;
        }

        update!(project_image {
            image_url,
            image_path: Some(image_path.clone()),
            caption: input.caption,
            is_cover: input.is_cover,
            display_order: input.display_order,
        })
        .await
    }
    .await;

    if let Err(error) = saved {
        let _ = storage::disk("s3")?.delete(&image_path).await;
        return Err(error);
    }

    if let Some(old_image_path) = old_image_path
        && old_image_path != image_path
    {
        let _ = storage::disk("s3")?.delete(&old_image_path).await;
    }

    Ok(())
}
