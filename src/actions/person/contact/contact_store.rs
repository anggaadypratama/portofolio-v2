use crate::domain::person::Contact;
use crate::domain::person::{FILE_LOC_CONTACT, build_file_name};
use crate::models::Contact as ContactModel;
use laravel::model::create;
use laravel::storage;

pub async fn execute(contact: Contact) -> laravel::Result<()> {
    let Some(icon) = contact.icon.as_ref() else {
        return Err(laravel::Error::msg("an icon is required to create a contact"));
    };

    let file_loc = format!("files/{FILE_LOC_CONTACT}");
    let filename = build_file_name(&contact, icon, |data| {
        let platform = &data.platform;
        let username = &data.username;
        format!("{platform}-{username}")
    });

    let icon_path = icon.store_as(file_loc, filename).disk("rustfs").await?;

    let saved = async {
        let icon_public_url = storage::disk("rustfs")?.url(&icon_path).await?;

        create!(ContactModel {
            platform: contact.platform,
            username: Some(contact.username),
            url: contact.url,
            icon_url: icon_public_url,
            icon_path: Some(icon_path.clone()),
            is_active: contact.is_active.unwrap_or(true),
            display_order: contact.display_order.unwrap_or(0),
        })
        .await
    }
    .await;

    if let Err(error) = saved {
        let _ = storage::disk("rustfs")?.delete(&icon_path).await;
        return Err(error);
    }

    Ok(())
}
