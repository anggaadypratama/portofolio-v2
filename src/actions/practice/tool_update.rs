use crate::domain::practice::FILE_LOC_TOOL;
use crate::models::Tool as ToolModel;
use crate::support::file::build_file_name;
use laravel::model::update;
use laravel::storage;

use super::tool_store::ToolInput;

pub async fn execute(mut tool: ToolModel, input: ToolInput) -> laravel::Result<()> {
    let Some(icon) = input.icon.as_ref() else {
        return update!(tool {
            category_id: input.category_id,
            name: input.name,
        })
        .await
        .map(|_| ());
    };

    let old_icon_path = tool.icon_path.clone();
    let file_loc = format!("files/{FILE_LOC_TOOL}");
    let filename = build_file_name(&input, icon, |data| data.name.clone());
    let icon_path = icon.store_as(file_loc, filename).disk("s3").await?;

    let saved = async {
        let icon_url = storage::disk("s3")?.url(&icon_path).await?;

        update!(tool {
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

    if let Some(old_icon_path) = old_icon_path
        && old_icon_path != icon_path
    {
        let _ = storage::disk("s3")?.delete(&old_icon_path).await;
    }

    Ok(())
}
