use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Certification {
    pub id: Uuid,
    pub name: String,
    pub issuing_organization: String,
    pub issue_date: Date,
    pub expiration_date: Option<Date>,
    pub credential_id: Option<String>,
    pub credential_url: Option<String>,
    pub badge_url: Option<String>,
    pub badge_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}
