use crate::models::Contact as ContactModel;
use laravel::model::update;
use laravel::storage;

pub async fn execute(mut contact: ContactModel) -> laravel::Result<()> {
    update!(contact {
        deleted_at: laravel::now()
    })
    .await?;

    if let Some(icon_path) = contact.icon_path.as_deref() {
        let _ = storage::disk("rustfs")?.delete(icon_path).await;
    }

    Ok(())
}
