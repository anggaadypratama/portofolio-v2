use crate::domain::practice::FILE_LOC_CERTIFICATION_BADGE;
use crate::models::Certification as CertificationModel;
use crate::support::file::build_file_name;
use laravel::model::update;
use laravel::storage;

use super::certification_store::CertificationInput;

pub async fn execute(mut certification: CertificationModel, input: CertificationInput) -> laravel::Result<()> {
    let Some(badge) = input.badge.as_ref() else {
        if input.remove_badge {
            let old_badge_path = certification.badge_path.clone();

            update!(certification {
                name: input.name,
                issuing_organization: input.issuing_organization,
                issue_date: input.issue_date,
                expiration_date: input.expiration_date,
                credential_id: input.credential_id,
                credential_url: input.credential_url,
                badge_url: None,
                badge_path: None,
            })
            .await?;

            if let Some(old_badge_path) = old_badge_path {
                let _ = storage::disk("s3")?.delete(&old_badge_path).await;
            }

            return Ok(());
        }

        return update!(certification {
            name: input.name,
            issuing_organization: input.issuing_organization,
            issue_date: input.issue_date,
            expiration_date: input.expiration_date,
            credential_id: input.credential_id,
            credential_url: input.credential_url,
        })
        .await
        .map(|_| ());
    };

    let old_badge_path = certification.badge_path.clone();
    let file_loc = format!("files/{FILE_LOC_CERTIFICATION_BADGE}");
    let filename = build_file_name(&input, badge, |data| data.name.clone());
    let badge_path = badge.store_as(file_loc, filename).disk("s3").await?;

    let saved = async {
        let badge_url = storage::disk("s3")?.url(&badge_path).await?;

        update!(certification {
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

    if let Some(old_badge_path) = old_badge_path
        && old_badge_path != badge_path
    {
        let _ = storage::disk("s3")?.delete(&old_badge_path).await;
    }

    Ok(())
}
