use crate::domain::practice::FILE_LOC_TOOL;
use crate::models::Tool as ToolModel;
use crate::support::file::build_file_name;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::storage;
use laravel::str::Uuid;

pub struct ToolInput {
    pub category_id: Uuid,
    pub name: String,
    pub icon: Option<UploadedFile>,
}

pub async fn execute(input: ToolInput) -> laravel::Result<()> {
    let Some(icon) = input.icon.as_ref() else {
        return Err(laravel::Error::msg("an icon is required to create a tool"));
    };

    let file_loc = format!("files/{FILE_LOC_TOOL}");
    let filename = build_file_name(&input, icon, |data| data.name.clone());
    let icon_path = icon.store_as(file_loc, filename).disk("s3").await?;

    let saved = async {
        let icon_url = storage::disk("s3")?.url(&icon_path).await?;

        create!(ToolModel {
            category_id: input.category_id,
            name: input.name,
            icon_url,
            icon_path: Some(icon_path.clone()),
        })
        .await
    }
    .await;

    if let Err(error) = saved {
        let _ = storage::disk("s3")?.delete(&icon_path).await;
        return Err(error);
    }

    Ok(())
}
