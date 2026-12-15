use app::models::{Category, Ingredient, Menu, MenuIngredient, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn ingredient_can_be_created_updated_searched_and_deleted(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    app.post("/ingredients")
        .acting_as(&user)
        .form([
            ("name", "Tepung"),
            ("kind", "Bahan Utama"),
            ("unit", "kg"),
            ("unit_price", "12000"),
            ("supplier", "Pasar"),
        ])
        .await
        .assert_redirect_to("/ingredients");
    let ingredient = Ingredient::query().first().await?.expect("created");
    app.get("/ingredients?search=Pasar")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Tepung");
    app.get(&format!("/ingredients/{}/edit", ingredient.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Tepung");
    app.post(&format!("/ingredients/{}", ingredient.id))
        .acting_as(&user)
        .form([
            ("name", "Tepung Terigu"),
            ("kind", "Bahan Utama"),
            ("unit", "kg"),
            ("unit_price", "13000"),
            ("supplier", "Pasar"),
        ])
        .await
        .assert_redirect_to("/ingredients");
    assert_eq!(Ingredient::find_or_fail(ingredient.id).await?.name, "Tepung Terigu");
    app.post(&format!("/ingredients/{}/delete", ingredient.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/ingredients");
    assert_eq!(Ingredient::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn used_ingredient_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "makanan"
    })
    .await?;
    let ingredient = create!(Ingredient {
        name: "Tepung",
        kind: "Bahan",
        unit: "kg",
        unit_price: "1000".parse::<laravel::numeric::Decimal>().unwrap(),
        supplier: None::<String>
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: "10000".parse::<laravel::numeric::Decimal>().unwrap(),
        target_margin: "30".parse::<laravel::numeric::Decimal>().unwrap(),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    create!(MenuIngredient {
        menu_id: menu.id,
        ingredient_id: ingredient.id,
        quantity: "1".parse::<laravel::numeric::Decimal>().unwrap()
    })
    .await?;
    app.post(&format!("/ingredients/{}/delete", ingredient.id))
        .acting_as(&user)
        .await
        .assert_invalid(&["ingredient"]);
    assert_eq!(Ingredient::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn guest_and_invalid_prices_are_rejected(app: Application) -> laravel::Result<()> {
    app.get("/ingredients").await.assert_redirect_to("/login");
    let user = create!(User::factory() { password: "password" }).await?;
    app.post("/ingredients")
        .acting_as(&user)
        .form([
            ("name", "Tepung"),
            ("kind", "Bahan"),
            ("unit", "kg"),
            ("unit_price", "-1"),
        ])
        .await
        .assert_invalid(&["unit_price"]);
    assert_eq!(Ingredient::query().count().await?, 0);
    Ok(())
}
