use crate::models::Certification as CertificationModel;

pub async fn execute() -> laravel::Result<Vec<CertificationModel>> {
    CertificationModel::query()
        .filter(CertificationModel::deleted_at.is_null())
        .order_by(CertificationModel::issue_date.desc())
        .get()
        .await
}
