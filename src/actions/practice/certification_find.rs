use laravel::str::Uuid;

use crate::models::Certification as CertificationModel;

pub async fn execute(id: Uuid) -> laravel::Result<CertificationModel> {
    CertificationModel::query()
        .filter(CertificationModel::id.eq(id))
        .filter(CertificationModel::deleted_at.is_null())
        .first_or_fail()
        .await
}
