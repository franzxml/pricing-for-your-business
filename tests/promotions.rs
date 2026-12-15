use app::models::{Category, Ingredient, Menu, MenuIngredient, Promotion, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

#[laravel::test]
async fn promotion_keeps_snapshots_and_uses_menu_target_when_blank(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let mut menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: d("20000"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let mut ingredient = create!(Ingredient {
        name: "Tepung",
        kind: "Bahan",
        unit: "kg",
        unit_price: d("10000"),
        supplier: None::<String>
    })
    .await?;
    create!(MenuIngredient {
        menu_id: menu.id,
        ingredient_id: ingredient.id,
        quantity: d("1")
    })
    .await?;
    let menu_id = menu.id.to_string();
    app.get("/promotions/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Roti");
    app.post("/promotions")
        .acting_as(&user)
        .form([
            ("name", "Promo"),
            ("menu_id", menu_id.as_str()),
            ("discount_type", "persentase"),
            ("discount", "25"),
            ("target_margin", ""),
        ])
        .await
        .assert_redirect_to("/promotions");
    let promo = Promotion::query().first().await?.unwrap();
    assert_eq!(promo.target_margin, d("30"));
    assert_eq!(promo.promo_price, d("15000"));
    assert_eq!(promo.cost_snapshot, d("10000"));
    update!(menu {
        selling_price: d("30000")
    })
    .await?;
    update!(ingredient { unit_price: d("20000") }).await?;
    let saved = Promotion::find_or_fail(promo.id).await?;
    assert_eq!(saved.normal_price, d("20000"));
    assert_eq!(saved.cost_snapshot, d("10000"));
    app.get("/promotions")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Promo");
    app.get(&format!("/promotions/{}/edit", promo.id))
        .acting_as(&user)
        .await
        .assert_ok();
    app.post(&format!("/promotions/{}/delete", promo.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/promotions");
    assert_eq!(Promotion::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn excessive_discount_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: d("200"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let id = menu.id.to_string();
    app.post("/promotions")
        .acting_as(&user)
        .form([
            ("name", "Promo"),
            ("menu_id", id.as_str()),
            ("discount_type", "persentase"),
            ("discount", "101"),
        ])
        .await
        .assert_invalid(&["discount"]);
    app.post("/promotions")
        .acting_as(&user)
        .form([
            ("name", "Promo"),
            ("menu_id", id.as_str()),
            ("discount_type", "nominal_tetap"),
            ("discount", "201"),
        ])
        .await
        .assert_invalid(&["discount"]);
    assert_eq!(Promotion::query().count().await?, 0);
    Ok(())
}
