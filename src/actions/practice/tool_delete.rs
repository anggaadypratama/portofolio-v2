use laravel::model::update;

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

    Ok(())
}
