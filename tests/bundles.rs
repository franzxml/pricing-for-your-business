use app::models::{Bundle, BundleItem, Category, Menu, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

#[laravel::test]
async fn bundle_requires_two_portions_and_allows_two_from_one_menu(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: d("10000"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let id = menu.id.to_string();
    app.get("/bundles/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Roti");
    app.post("/bundles")
        .acting_as(&user)
        .form([
            ("name", "Paket"),
            ("price", "15000"),
            ("status", "aktif"),
            ("items[0][menu_id]", id.as_str()),
            ("items[0][quantity]", "1"),
        ])
        .await
        .assert_invalid(&["items"]);
    app.post("/bundles")
        .acting_as(&user)
        .form([
            ("name", "Paket"),
            ("price", "15000"),
            ("status", "aktif"),
            ("items[0][menu_id]", id.as_str()),
            ("items[0][quantity]", "2"),
        ])
        .await
        .assert_redirect_to("/bundles");
    let bundle = Bundle::query().first().await?.unwrap();
    assert_eq!(BundleItem::query().count().await?, 1);
    app.get("/bundles")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Roti (2x)");
    app.get(&format!("/bundles/{}/edit", bundle.id))
        .acting_as(&user)
        .await
        .assert_ok();
    app.post(&format!("/bundles/{}/delete", bundle.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/bundles");
    assert_eq!(BundleItem::query().count().await?, 0);
    Ok(())
}
