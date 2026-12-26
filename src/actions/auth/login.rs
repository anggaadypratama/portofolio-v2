use std::net::IpAddr;

use laravel::auth::Auth;
use laravel::rate_limit::{self, Limit};

use crate::domain::auth::{Credentials, MAX_LOGIN_ATTEMPTS, throttle_key};
use crate::models::User;

pub async fn execute(auth: Auth<User>, credentials: &Credentials, ip: IpAddr) -> laravel::Result<()> {
    let limit = Limit::per_minute(MAX_LOGIN_ATTEMPTS);
    let key = throttle_key(credentials.email(), ip);

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth
        .attempt(credentials.email(), credentials.password())
        .remember(credentials.remember())
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(())
}
