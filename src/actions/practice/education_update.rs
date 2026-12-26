use crate::models::Education as EducationModel;
use laravel::model::update;

use super::education_store::EducationInput;

pub async fn execute(mut education: EducationModel, input: EducationInput) -> laravel::Result<()> {
    update!(education {
        institution_name: input.institution_name,
        degree: input.degree,
        field_of_study: input.field_of_study,
        start_date: input.start_date,
        end_date: input.end_date,
        gpa: input.gpa,
        description: input.description,
    })
    .await
    .map(|_| ())
}
