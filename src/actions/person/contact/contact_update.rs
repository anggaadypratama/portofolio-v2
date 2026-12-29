use crate::domain::person::Contact;
use crate::domain::person::FILE_LOC_CONTACT;
use crate::models::Contact as ContactModel;
use crate::support::file::build_file_name;
use laravel::model::update;
use laravel::storage;

pub async fn execute(mut contact: ContactModel, input: Contact) -> laravel::Result<()> {
    let is_active = input.is_active.unwrap_or(contact.is_active);
    let display_order = input.display_order.unwrap_or(contact.display_order);

    let Some(icon) = input.icon.as_ref() else {
        return update!(contact {
            platform: input.platform,
            username: Some(input.username),
            url: input.url,
            is_active,
            display_order,
        })
        .await
        .map(|_| ());
    };

    let old_icon_path = contact.icon_path.clone();
    let file_loc = format!("files/{FILE_LOC_CONTACT}");

    let filename = build_file_name(&input, icon, |data| {
        let platform = &data.platform;
        let username = &data.username;
        format!("{platform}-{username}")
    });

    let icon_path = icon.store_as(file_loc, filename).disk("s3").await?;

    let saved = async {
        let icon_public_url = storage::disk("s3")?.url(&icon_path).await?;

        update!(contact {
            platform: input.platform,
            username: Some(input.username),
            url: input.url,
            icon_url: icon_public_url,
            icon_path: Some(icon_path.clone()),
            is_active,
            display_order,
        })
        .await
    }
    .await;

    if let Err(error) = saved {
        let _ = storage::disk("s3")?.delete(&icon_path).await;
        return Err(error);
    }

    if let Some(old_icon_path) = old_icon_path
        && old_icon_path != icon_path
    {
        let _ = storage::disk("s3")?.delete(&old_icon_path).await;
    }

    Ok(())
}
