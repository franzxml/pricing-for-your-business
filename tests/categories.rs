use app::models::{Category, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_categories(app: Application) {
    app.get("/categories").await.assert_redirect_to("/login");
    app.post("/categories")
        .form([("name", "Minuman")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn categories_are_normalized_and_reused(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    app.post("/categories")
        .acting_as(&user)
        .form([("name", "  Makanan   Utama  ")])
        .await
        .assert_redirect_to("/categories");
    app.post("/categories")
        .acting_as(&user)
        .form([("name", "makanan utama")])
        .await
        .assert_redirect_to("/categories");
    assert_eq!(Category::query().count().await?, 1);
    app.get("/categories")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Makanan Utama");
    Ok(())
}

#[laravel::test]
async fn category_name_must_be_nonblank_and_at_most_100_characters(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    app.post("/categories")
        .acting_as(&user)
        .form([("name", "   ")])
        .await
        .assert_invalid(&["name"]);
    let long = "a".repeat(101);
    app.post("/categories")
        .acting_as(&user)
        .form([("name", long.as_str())])
        .await
        .assert_invalid(&["name"]);
    assert_eq!(Category::query().count().await?, 0);
    Ok(())
}
