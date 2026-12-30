use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::Valid;

use crate::actions::practice::{education_delete, education_find, education_index, education_store, education_update};
use crate::models::Education as EducationModel;

#[laravel::input]
#[validate(authenticated)]
pub struct EducationInput {
    #[validate(required, max_length(255))]
    institution_name: String,
    #[validate(required, max_length(255))]
    degree: String,
    #[validate(required, max_length(255))]
    field_of_study: String,
    #[validate(required)]
    start_date: Date,
    #[validate(after_or_equal(start_date))]
    end_date: Option<Date>,
    #[validate(max_length(50))]
    gpa: Option<String>,
    description: Option<String>,
}

#[laravel::query]
pub struct EducationFilters {
    pub education_id: Option<Uuid>,
}

pub async fn index(Query(filters): Query<EducationFilters>) -> laravel::Result<Page> {
    let educations = education_index::execute().await?;
    let education_id = filters.education_id;

    Ok(inertia::render(
        "admin/educations/Index",
        props! {
            educations,
            education => inertia::optional(async move || {
                let Some(id) = education_id else {
                    return Ok(Option::<EducationModel>::None);
                };

                education_find::execute(id).await.map(Some)
            }),
        },
    ))
}

pub async fn store(Valid(form): Valid<EducationInput>) -> laravel::Result<Redirect> {
    education_store::execute(education_store::EducationInput {
        institution_name: form.institution_name,
        degree: form.degree,
        field_of_study: form.field_of_study,
        start_date: form.start_date,
        end_date: form.end_date,
        gpa: form.gpa,
        description: form.description,
    })
    .await?;

    inertia::flash("toast", "Pendidikan ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::practice::education::index))
}

pub async fn update(education: EducationModel, Valid(form): Valid<EducationInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(education.deleted_at.is_some(), 404)?;

    education_update::execute(
        education,
        education_store::EducationInput {
            institution_name: form.institution_name,
            degree: form.degree,
            field_of_study: form.field_of_study,
            start_date: form.start_date,
            end_date: form.end_date,
            gpa: form.gpa,
            description: form.description,
        },
    )
    .await?;

    inertia::flash("toast", "Pendidikan diperbarui.")?;

    Ok(redirect!(crate::http::handlers::practice::education::index))
}

pub async fn destroy(education: EducationModel) -> laravel::Result<Redirect> {
    laravel::abort_if(education.deleted_at.is_some(), 404)?;

    education_delete::execute(education).await?;

    inertia::flash("toast", "Pendidikan dihapus.")?;

    Ok(redirect!(crate::http::handlers::practice::education::index))
}
