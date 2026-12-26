use laravel::config::filesystems::{Filesystems, S3Disk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    let access_key: String = env.get("RUSTFS_ACCESS_KEY").unwrap_or_default();
    let secret_key: String = env.get("RUSTFS_SECRET_KEY").unwrap_or_default();

    let mut disk = S3Disk::new(
        env.get::<String>("RUSTFS_BUCKET")
            .unwrap_or_else(|| "portofolio".into()),
        env.get::<String>("RUSTFS_REGION").unwrap_or_else(|| "us-east-1".into()),
    )
    .endpoint(
        env.get::<String>("RUSTFS_ENDPOINT")
            .unwrap_or_else(|| "http://localhost:9000".into()),
    )
    .path_style()
    .public_url(
        env.get::<String>("RUSTFS_PUBLIC_URL")
            .unwrap_or_else(|| "http://localhost:9000/portofolio".into()),
    );

    if !access_key.is_empty() && !secret_key.is_empty() {
        disk = disk.credentials(access_key, secret_key);
    }

    filesystems.add_disk("rustfs", disk);

    filesystems
}
