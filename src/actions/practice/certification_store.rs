use crate::domain::practice::FILE_LOC_CERTIFICATION_BADGE;
use crate::models::Certification as CertificationModel;
use crate::support::file::build_file_name;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::storage;
use laravel::time::civil::Date;

pub struct CertificationInput {
    pub name: String,
    pub issuing_organization: String,
    pub issue_date: Date,
    pub expiration_date: Option<Date>,
    pub credential_id: Option<String>,
    pub credential_url: Option<String>,
    pub badge: Option<UploadedFile>,
    pub remove_badge: bool,
}

pub async fn execute(input: CertificationInput) -> laravel::Result<()> {
    let Some(badge) = input.badge.as_ref() else {
        return create!(CertificationModel {
            name: input.name,
            issuing_organization: input.issuing_organization,
            issue_date: input.issue_date,
            expiration_date: input.expiration_date,
            credential_id: input.credential_id,
            credential_url: input.credential_url,
            badge_url: None,
            badge_path: None,
        })
        .await
        .map(|_| ());
    };

    let file_loc = format!("files/{FILE_LOC_CERTIFICATION_BADGE}");
    let filename = build_file_name(&input, badge, |data| data.name.clone());
    let badge_path = badge.store_as(file_loc, filename).disk("s3").await?;

    let saved = async {
        let badge_url = storage::disk("s3")?.url(&badge_path).await?;

        create!(CertificationModel {
            name: input.name,
            issuing_organization: input.issuing_organization,
            issue_date: input.issue_date,
            expiration_date: input.expiration_date,
            credential_id: input.credential_id,
            credential_url: input.credential_url,
            badge_url: Some(badge_url),
            badge_path: Some(badge_path.clone()),
        })
        .await
    }
    .await;

    if let Err(error) = saved {
        let _ = storage::disk("s3")?.delete(&badge_path).await;
        return Err(error);
    }

    Ok(())
}
