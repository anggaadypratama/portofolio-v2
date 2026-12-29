use laravel::model::update;
use laravel::storage;

use crate::models::Tool as ToolModel;

pub async fn execute(mut tool: ToolModel) -> laravel::Result<()> {
    let projects = tool.projects().get().await?;

    for project in projects {
        project.tools().detach(tool.id).await?;
    }

    update!(tool {
        deleted_at: laravel::now()
    })
    .await?;

    if let Some(icon_path) = tool.icon_path.as_deref() {
        let _ = storage::disk("s3")?.delete(icon_path).await;
    }

    Ok(())
}
