use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Valid;

use crate::actions::practice::{education_delete, education_store, education_update};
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

pub async fn index() -> laravel::Result<Page> {
    let educations = EducationModel::query()
        .filter(EducationModel::deleted_at.is_null())
        .order_by(EducationModel::start_date.desc())
        .get()
        .await?;

    Ok(inertia::render("admin/educations/Index", props! { educations }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "admin/educations/Form",
        props! {
            education => Option::<EducationModel>::None,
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

pub async fn edit(education: EducationModel) -> laravel::Result<Page> {
    laravel::abort_if(education.deleted_at.is_some(), 404)?;

    Ok(inertia::render("admin/educations/Form", props! { education }))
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
