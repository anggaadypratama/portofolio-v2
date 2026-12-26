use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::Valid;

use crate::actions::practice::{certification_delete, certification_store, certification_update};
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
    #[validate(url, max_length(255))]
    badge_url: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let certifications = CertificationModel::query()
        .filter(CertificationModel::deleted_at.is_null())
        .order_by(CertificationModel::issue_date.desc())
        .get()
        .await?;

    Ok(inertia::render("admin/certifications/Index", props! { certifications }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "admin/certifications/Form",
        props! {
            certification => Option::<CertificationModel>::None,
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
        badge_url: form.badge_url,
    })
    .await?;

    inertia::flash("toast", "Sertifikasi ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::practice::certification::index))
}

pub async fn edit(certification: CertificationModel) -> laravel::Result<Page> {
    laravel::abort_if(certification.deleted_at.is_some(), 404)?;

    Ok(inertia::render("admin/certifications/Form", props! { certification }))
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
            badge_url: form.badge_url,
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
