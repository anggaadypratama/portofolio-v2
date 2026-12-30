use laravel::str::Uuid;

use crate::models::Contact as ContactModel;

pub async fn execute(id: Uuid) -> laravel::Result<ContactModel> {
    ContactModel::query()
        .filter(ContactModel::id.eq(id))
        .filter(ContactModel::deleted_at.is_null())
        .first_or_fail()
        .await
}
