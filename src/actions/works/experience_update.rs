use crate::models::Experience as ExperienceModel;
use laravel::model::update;

use super::experience_store::ExperienceInput;

pub async fn execute(mut experience: ExperienceModel, input: ExperienceInput) -> laravel::Result<()> {
    update!(experience {
        company_name: input.company_name,
        role_title: input.role_title,
        employment_type: input.employment_type,
        start_date: input.start_date,
        end_date: input.end_date,
        description: input.description,
    })
    .await
    .map(|_| ())
}
