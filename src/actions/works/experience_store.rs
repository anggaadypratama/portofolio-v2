use crate::models::Experience as ExperienceModel;
use laravel::model::create;
use laravel::time::civil::Date;

pub struct ExperienceInput {
    pub company_name: String,
    pub role_title: String,
    pub employment_type: String,
    pub start_date: Date,
    pub end_date: Option<Date>,
    pub description: String,
}

pub async fn execute(input: ExperienceInput) -> laravel::Result<()> {
    create!(ExperienceModel {
        company_name: input.company_name,
        role_title: input.role_title,
        employment_type: input.employment_type,
        start_date: input.start_date,
        end_date: input.end_date,
        description: input.description,
    })
    .await?;

    Ok(())
}
