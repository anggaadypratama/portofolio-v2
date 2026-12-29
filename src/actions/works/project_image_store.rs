use crate::domain::works::FILE_LOC_PROJECT_IMAGE;
use crate::models::ProjectImage as ProjectImageModel;
use crate::support::file::build_file_name;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::storage;
use laravel::str::Uuid;

pub struct ProjectImageInput {
    pub image: Option<UploadedFile>,
    pub caption: Option<String>,
    pub is_cover: bool,
    pub display_order: i32,
}

pub async fn execute(project_id: Uuid, input: ProjectImageInput) -> laravel::Result<()> {
    let Some(image) = input.image.as_ref() else {
        return Err(laravel::Error::msg("an image is required to create a project image"));
    };

    let file_loc = format!("files/{FILE_LOC_PROJECT_IMAGE}");
    let filename = build_file_name(project_id, image, |id| id.to_string());
    let image_path = image.store_as(file_loc, filename).disk("s3").await?;

    let saved = async {
        let image_url = storage::disk("s3")?.url(&image_path).await?;

        if input.is_cover {
            clear_covers(project_id, None).await?;
        }

        create!(ProjectImageModel {
            project_id,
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

    Ok(())
}

pub async fn clear_covers(project_id: Uuid, except: Option<Uuid>) -> laravel::Result<()> {
    let mut query = ProjectImageModel::query()
        .filter(ProjectImageModel::project_id.eq(project_id))
        .filter(ProjectImageModel::is_cover.eq(true))
        .filter(ProjectImageModel::deleted_at.is_null());

    if let Some(except) = except {
        query = query.filter(!ProjectImageModel::id.eq(except));
    }

    let covers = query.get().await?;
    for mut cover in covers {
        update!(cover { is_cover: false }).await?;
    }

    Ok(())
}
