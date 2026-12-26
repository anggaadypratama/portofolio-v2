use crate::models::Education as EducationModel;
use laravel::model::create;
use laravel::time::civil::Date;

pub struct EducationInput {
    pub institution_name: String,
    pub degree: String,
    pub field_of_study: String,
    pub start_date: Date,
    pub end_date: Option<Date>,
    pub gpa: Option<String>,
    pub description: Option<String>,
}

pub async fn execute(input: EducationInput) -> laravel::Result<()> {
    create!(EducationModel {
        institution_name: input.institution_name,
        degree: input.degree,
        field_of_study: input.field_of_study,
        start_date: input.start_date,
        end_date: input.end_date,
        gpa: input.gpa,
        description: input.description,
    })
    .await?;

    Ok(())
}
