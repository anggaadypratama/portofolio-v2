use std::net::IpAddr;

use laravel::hash::Password;

/// Failed sign-in attempts allowed per email and address each minute.
pub const MAX_LOGIN_ATTEMPTS: u32 = 5;

/// The credentials a visitor submits on the sign-in form.
pub struct Credentials {
    email: String,
    password: Password,
    remember: bool,
}

impl Credentials {
    pub fn new(email: String, password: Password, remember: bool) -> Self {
        Self {
            email,
            password,
            remember,
        }
    }

    pub fn email(&self) -> &str {
        &self.email
    }

    pub fn password(&self) -> &Password {
        &self.password
    }

    pub fn remember(&self) -> bool {
        self.remember
    }
}

/// Identifies one email's sign-in attempts from one address.
pub fn throttle_key(email: &str, ip: IpAddr) -> String {
    format!("login:{email}|{ip}")
}
