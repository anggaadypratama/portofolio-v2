use crate::models::Contact as ContactModel;

pub async fn execute() -> laravel::Result<Vec<ContactModel>> {
    ContactModel::query()
        .filter(ContactModel::deleted_at.is_null())
        .order_by(ContactModel::display_order.asc())
        .order_by(ContactModel::created_at.desc())
        .get()
        .await
}
