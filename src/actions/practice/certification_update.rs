use crate::models::Certification as CertificationModel;
use laravel::model::update;

use super::certification_store::CertificationInput;

pub async fn execute(mut certification: CertificationModel, input: CertificationInput) -> laravel::Result<()> {
    update!(certification {
        name: input.name,
        issuing_organization: input.issuing_organization,
        issue_date: input.issue_date,
        expiration_date: input.expiration_date,
        credential_id: input.credential_id,
        credential_url: input.credential_url,
        badge_url: input.badge_url,
    })
    .await
    .map(|_| ())
}
