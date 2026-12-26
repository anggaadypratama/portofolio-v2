use laravel::http::UploadedFile;
use laravel::str::{self, Str};

pub static TABLE_CONTACT: &str = "contacts";
pub static FILE_LOC_CONTACT: &str = "contacts";

pub struct Contact {
    pub platform: String,
    pub username: String,
    pub url: String,
    pub icon: Option<UploadedFile>,
    pub is_active: Option<bool>,
    pub display_order: Option<i32>,
}

impl Contact {
    pub fn new(username: String, platform: String, url: String) -> Self {
        Self {
            username,
            platform,
            url,
            icon: None,
            is_active: None,
            display_order: None,
        }
    }

    pub fn icon(mut self, icon: Option<UploadedFile>) -> Self {
        self.icon = icon;
        self
    }

    pub fn is_active(mut self, is_active: Option<bool>) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn display_order(mut self, display_order: Option<i32>) -> Self {
        self.display_order = display_order;
        self
    }
}

pub fn build_file_name(contact: &Contact, icon: &UploadedFile) -> String {
    let extension = icon.extension().unwrap_or("png");
    let platform = contact.platform.slug();
    let username = contact.username.slug();
    let suffix = str::random(8);

    format!("{platform}-{username}-{suffix}.{extension}")
}
