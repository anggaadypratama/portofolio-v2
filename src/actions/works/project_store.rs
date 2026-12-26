use crate::models::Project as ProjectModel;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::time::civil::Date;

pub struct ProjectInput {
    pub title: String,
    pub slug: String,
    pub overview: String,
    pub description: String,
    pub start_date: Date,
    pub end_date: Option<Date>,
    pub is_featured: bool,
    pub experience_id: Option<Uuid>,
    pub tool_ids: Vec<Uuid>,
}

pub async fn execute(input: ProjectInput) -> laravel::Result<ProjectModel> {
    let project = create!(ProjectModel {
        title: input.title,
        slug: input.slug,
        overview: input.overview,
        description: input.description,
        start_date: input.start_date,
        end_date: input.end_date,
        is_featured: input.is_featured,
        experience_id: input.experience_id,
    })
    .await?;

    project.tools().sync(&input.tool_ids).await?;

    Ok(project)
}
