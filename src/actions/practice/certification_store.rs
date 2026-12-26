use crate::models::Certification as CertificationModel;
use laravel::model::create;
use laravel::time::civil::Date;

pub struct CertificationInput {
    pub name: String,
    pub issuing_organization: String,
    pub issue_date: Date,
    pub expiration_date: Option<Date>,
    pub credential_id: Option<String>,
    pub credential_url: Option<String>,
    pub badge_url: Option<String>,
}

pub async fn execute(input: CertificationInput) -> laravel::Result<()> {
    create!(CertificationModel {
        name: input.name,
        issuing_organization: input.issuing_organization,
        issue_date: input.issue_date,
        expiration_date: input.expiration_date,
        credential_id: input.credential_id,
        credential_url: input.credential_url,
        badge_url: input.badge_url,
    })
    .await?;

    Ok(())
}
