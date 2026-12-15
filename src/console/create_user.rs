use crate::models::User;
use laravel::console::{Console, command};
use laravel::model::create;

/// Create an administrator interactively.
#[command("admin:create")]
pub async fn create_user(console: &mut Console) -> laravel::Result<()> {
    let username = console.ask("Nama pengguna").required(true).await?;
    let password = console
        .password("Kata sandi")
        .required(true)
        .validate(|value: &String| {
            if (8..=72).contains(&value.len()) {
                Ok(())
            } else {
                Err("Kata sandi harus 8–72 byte.")
            }
        })
        .await?;
    create!(User {
        username: &username,
        password: &password
    })
    .await?;
    console.success("Pengguna berhasil dibuat.");
    Ok(())
}
