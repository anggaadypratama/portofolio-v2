use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::Valid;

use crate::actions::works::{
    experience_delete, experience_find, experience_index, experience_store, experience_update,
};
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

#[laravel::query]
pub struct ExperienceFilters {
    pub experience_id: Option<Uuid>,
}

pub async fn index(Query(filters): Query<ExperienceFilters>) -> laravel::Result<Page> {
    let experiences = experience_index::execute().await?;
    let experience_id = filters.experience_id;

    Ok(inertia::render(
        "admin/experiences/Index",
        props! {
            experiences,
            experience => inertia::optional(async move || {
                let Some(id) = experience_id else {
                    return Ok(Option::<ExperienceModel>::None);
                };

                experience_find::execute(id).await.map(Some)
            }),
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
