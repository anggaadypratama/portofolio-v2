use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::Valid;

use crate::actions::practice::{
    certification_delete, certification_find, certification_index, certification_store, certification_update,
};
use crate::models::Certification as CertificationModel;

#[laravel::input]
#[validate(authenticated)]
pub struct CertificationInput {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(255))]
    issuing_organization: String,
    #[validate(required)]
    issue_date: Date,
    #[validate(after_or_equal(issue_date))]
    expiration_date: Option<Date>,
    #[validate(max_length(255))]
    credential_id: Option<String>,
    #[validate(url, max_length(255))]
    credential_url: Option<String>,
    #[validate(image, max_kilobytes(2048))]
    badge: Option<UploadedFile>,
    #[serde(default)]
    remove_badge: bool,
}

#[laravel::query]
pub struct CertificationFilters {
    pub certification_id: Option<Uuid>,
}

pub async fn index(Query(filters): Query<CertificationFilters>) -> laravel::Result<Page> {
    let certifications = certification_index::execute().await?;
    let certification_id = filters.certification_id;

    Ok(inertia::render(
        "admin/certifications/Index",
        props! {
            certifications,
            certification => inertia::optional(async move || {
                let Some(id) = certification_id else {
                    return Ok(Option::<CertificationModel>::None);
                };

                certification_find::execute(id).await.map(Some)
            }),
        },
    ))
}

pub async fn store(Valid(form): Valid<CertificationInput>) -> laravel::Result<Redirect> {
    certification_store::execute(certification_store::CertificationInput {
        name: form.name,
        issuing_organization: form.issuing_organization,
        issue_date: form.issue_date,
        expiration_date: form.expiration_date,
        credential_id: form.credential_id,
        credential_url: form.credential_url,
        badge: form.badge,
        remove_badge: form.remove_badge,
    })
    .await?;

    inertia::flash("toast", "Sertifikasi ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::practice::certification::index))
}

pub async fn update(
    certification: CertificationModel,
    Valid(form): Valid<CertificationInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(certification.deleted_at.is_some(), 404)?;

    certification_update::execute(
        certification,
        certification_store::CertificationInput {
            name: form.name,
            issuing_organization: form.issuing_organization,
            issue_date: form.issue_date,
            expiration_date: form.expiration_date,
            credential_id: form.credential_id,
            credential_url: form.credential_url,
            badge: form.badge,
            remove_badge: form.remove_badge,
        },
    )
    .await?;

    inertia::flash("toast", "Sertifikasi diperbarui.")?;

    Ok(redirect!(crate::http::handlers::practice::certification::index))
}

pub async fn destroy(certification: CertificationModel) -> laravel::Result<Redirect> {
    laravel::abort_if(certification.deleted_at.is_some(), 404)?;

    certification_delete::execute(certification).await?;

    inertia::flash("toast", "Sertifikasi dihapus.")?;

    Ok(redirect!(crate::http::handlers::practice::certification::index))
}
