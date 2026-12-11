use laravel::model::{HasMany, model};
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

use crate::models::Project;

#[model]
pub struct Experience {
    pub id: Uuid,
    pub company_name: String,
    pub role_title: String,
    pub employment_type: String,
    pub start_date: Date,
    pub end_date: Option<Date>,
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many]
    pub projects: HasMany<Project>,
}
