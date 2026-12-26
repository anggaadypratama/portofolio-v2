use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Valid;

use crate::actions::works::{experience_delete, experience_store, experience_update};
use crate::models::Experience as ExperienceModel;

#[laravel::input]
#[validate(authenticated)]
pub struct ExperienceInput {
    #[validate(required, max_length(255))]
    company_name: String,
    #[validate(required, max_length(255))]
    role_title: String,
    #[validate(required, max_length(255))]
    employment_type: String,
    #[validate(required)]
    start_date: Date,
    #[validate(after_or_equal(start_date))]
    end_date: Option<Date>,
    #[validate(required)]
    description: String,
}

pub async fn index() -> laravel::Result<Page> {
    let experiences = ExperienceModel::query()
        .filter(ExperienceModel::deleted_at.is_null())
        .order_by(ExperienceModel::start_date.desc())
        .order_by(ExperienceModel::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render("admin/experiences/Index", props! { experiences }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "admin/experiences/Form",
        props! {
            experience => Option::<ExperienceModel>::None,
        },
    ))
}

pub async fn store(Valid(form): Valid<ExperienceInput>) -> laravel::Result<Redirect> {
    experience_store::execute(experience_store::ExperienceInput {
        company_name: form.company_name,
        role_title: form.role_title,
        employment_type: form.employment_type,
        start_date: form.start_date,
        end_date: form.end_date,
        description: form.description,
    })
    .await?;

    inertia::flash("toast", "Pengalaman berhasil ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::works::experience::index))
}

pub async fn edit(experience: ExperienceModel) -> laravel::Result<Page> {
    laravel::abort_if(experience.deleted_at.is_some(), 404)?;

    Ok(inertia::render("admin/experiences/Form", props! { experience }))
}

pub async fn update(experience: ExperienceModel, Valid(form): Valid<ExperienceInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(experience.deleted_at.is_some(), 404)?;

    experience_update::execute(
        experience,
        experience_store::ExperienceInput {
            company_name: form.company_name,
            role_title: form.role_title,
            employment_type: form.employment_type,
            start_date: form.start_date,
            end_date: form.end_date,
            description: form.description,
        },
    )
    .await?;

    inertia::flash("toast", "Pengalaman berhasil diperbarui.")?;

    Ok(redirect!(crate::http::handlers::works::experience::index))
}

pub async fn destroy(experience: ExperienceModel) -> laravel::Result<Redirect> {
    laravel::abort_if(experience.deleted_at.is_some(), 404)?;

    experience_delete::execute(experience).await?;

    inertia::flash("toast", "Pengalaman dihapus.")?;

    Ok(redirect!(crate::http::handlers::works::experience::index))
}
