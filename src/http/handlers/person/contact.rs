use crate::actions::person::contact::{contact_delete, contact_store, contact_update};
use crate::domain::person::Contact;
use crate::models::Contact as ContactModel;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

#[laravel::input()]
#[validate(authenticated)]
pub struct ContactInput {
    #[validate(required, max_length(255))]
    username: String,
    #[validate(required, max_length(255))]
    platform: String,
    #[validate(required, url)]
    url: String,
    #[validate(required, image, max_kilobytes(2048))]
    icon: Option<UploadedFile>,
    is_active: Option<bool>,
    #[validate(min_value(0))]
    display_order: Option<i32>,
}

#[laravel::input()]
#[validate(authenticated)]
pub struct UpdateContactInput {
    #[validate(required, max_length(255))]
    username: String,
    #[validate(required, max_length(255))]
    platform: String,
    #[validate(required, url)]
    url: String,
    #[validate(image, max_kilobytes(2048))]
    icon: Option<UploadedFile>,
    is_active: Option<bool>,
    #[validate(min_value(0))]
    display_order: Option<i32>,
}

pub async fn index() -> laravel::Result<Page> {
    let contacts = ContactModel::query()
        .filter(ContactModel::deleted_at.is_null())
        .order_by(ContactModel::display_order.asc())
        .order_by(ContactModel::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render("admin/contacts/Index", props! { contacts }))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "admin/contacts/Form",
        props! {
            contact => Option::<ContactModel>::None,
        },
    ))
}

pub async fn store(input: ValidRequest<ContactInput>) -> laravel::Result<Redirect> {
    let (value, _) = input.into_parts();

    let contact = Contact::new(value.username, value.platform, value.url)
        .is_active(value.is_active)
        .display_order(value.display_order)
        .icon(value.icon);

    contact_store::execute(contact).await?;

    inertia::flash("toast", "Kontak berhasil ditambahkan.")?;

    Ok(redirect!(crate::http::handlers::person::contact::index))
}

pub async fn edit(contact: ContactModel) -> laravel::Result<Page> {
    laravel::abort_if(contact.deleted_at.is_some(), 404)?;

    Ok(inertia::render("admin/contacts/Form", props! { contact }))
}

pub async fn update(contact: ContactModel, input: ValidRequest<UpdateContactInput>) -> laravel::Result<Redirect> {
    laravel::abort_if(contact.deleted_at.is_some(), 404)?;

    let (value, _) = input.into_parts();

    let input = Contact::new(value.username, value.platform, value.url)
        .is_active(value.is_active)
        .display_order(value.display_order)
        .icon(value.icon);

    contact_update::execute(contact, input).await?;

    inertia::flash("toast", "Kontak berhasil diperbarui.")?;

    Ok(redirect!(crate::http::handlers::person::contact::index))
}

pub async fn destroy(contact: ContactModel) -> laravel::Result<Redirect> {
    laravel::abort_if(contact.deleted_at.is_some(), 404)?;

    contact_delete::execute(contact).await?;

    inertia::flash("toast", "Kontak dihapus.")?;

    Ok(redirect!(crate::http::handlers::person::contact::index))
}
