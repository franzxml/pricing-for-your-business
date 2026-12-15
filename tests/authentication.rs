use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn user_can_login_and_logout(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let response = app
        .post("/login")
        .form([("username", user.username.as_str()), ("password", "password")])
        .await;
    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);
    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see(&user.username);
    let logout = app.post("/logout").with_cookies_from(&response).await;
    logout.assert_redirect_to("/login").assert_guest();
    app.get("/dashboard")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn wrong_password_does_not_authenticate(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let response = app
        .post("/login")
        .form([("username", user.username.as_str()), ("password", "wrong")])
        .await;
    response.assert_guest();
    Ok(())
}

#[laravel::test]
async fn admin_can_be_created_interactively(app: Application) {
    app.command("admin:create")
        .expects_question("Nama pengguna", "administrator")
        .expects_password("Kata sandi", "strong-password")
        .await
        .assert_successful();
    app.post("/login")
        .form([("username", "administrator"), ("password", "strong-password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();
}

#[laravel::test]
async fn login_and_guest_session_cookies_expire_with_browser(app: Application) -> laravel::Result<()> {
    let guest = app.get("/login").await;
    let cookie = guest
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|cookie| cookie.starts_with("pricing_session="))
        .expect("session cookie")
        .to_ascii_lowercase();
    assert!(cookie.contains("httponly"));
    assert!(!cookie.contains("max-age="));
    assert!(!cookie.contains("expires="));
    let user = create!(User::factory() { password: "password" }).await?;
    let response = app
        .post("/login")
        .form([("username", user.username.as_str()), ("password", "password")])
        .await;
    let cookie = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|cookie| cookie.starts_with("pricing_session="))
        .expect("session cookie")
        .to_ascii_lowercase();
    assert!(cookie.contains("httponly"));
    assert!(!cookie.contains("max-age="));
    assert!(!cookie.contains("expires="));
    Ok(())
}
