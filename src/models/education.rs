use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Education {
    pub id: Uuid,
    pub institution_name: String,
    pub degree: String,
    pub field_of_study: String,
    pub start_date: Date,
    pub end_date: Option<Date>,
    pub gpa: Option<String>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}
