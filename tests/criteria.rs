use app::models::{Criterion, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn criteria_are_unique_and_weights_stay_between_one_and_five(app: Application) -> laravel::Result<()> {
    app.get("/criteria").await.assert_redirect_to("/login");
    let user = create!(User::factory() { password: "password" }).await?;
    app.post("/criteria")
        .acting_as(&user)
        .form([("name", "HPP"), ("weight", "4")])
        .await
        .assert_redirect_to("/criteria");
    app.post("/criteria")
        .acting_as(&user)
        .form([("name", "HPP"), ("weight", "2")])
        .await
        .assert_invalid(&["name"]);
    app.post("/criteria")
        .acting_as(&user)
        .form([("name", "Lain"), ("weight", "2")])
        .await
        .assert_invalid(&["name"]);
    app.post("/criteria")
        .acting_as(&user)
        .form([("name", "Margin"), ("weight", "6")])
        .await
        .assert_invalid(&["weight"]);
    let criterion = Criterion::query().first().await?.expect("criterion");
    app.post(&format!("/criteria/{}", criterion.id))
        .acting_as(&user)
        .form([("name", "Margin"), ("weight", "3")])
        .await
        .assert_redirect_to("/criteria");
    let updated = Criterion::find_or_fail(criterion.id).await?;
    assert_eq!(updated.kind, "benefit");
    app.get("/criteria")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("100.00%");
    app.post(&format!("/criteria/{}/delete", criterion.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/criteria");
    assert_eq!(Criterion::query().count().await?, 0);
    Ok(())
}
