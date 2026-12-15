use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_directed_to_login(app: Application) {
    app.get("/").await.assert_redirect_to("/dashboard");
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/login").await.assert_ok().assert_see("Nama pengguna");
}
