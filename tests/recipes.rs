use app::models::{Category, Ingredient, Menu, MenuIngredient, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn recipe_calculates_current_cost_and_prevents_duplicate_or_invalid_quantity(
    app: Application,
) -> laravel::Result<()> {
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
        unit_price: "10000".parse::<Decimal>().unwrap(),
        supplier: None::<String>
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: "20000".parse::<Decimal>().unwrap(),
        target_margin: "30".parse::<Decimal>().unwrap(),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let path = format!("/menu/{}/ingredients", menu.id);
    let ingredient_id = ingredient.id.to_string();
    app.get(&path)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Belum tersedia");
    app.post(&path)
        .acting_as(&user)
        .form([("ingredient_id", ingredient_id.as_str()), ("quantity", "0")])
        .await
        .assert_invalid(&["quantity"]);
    app.post(&path)
        .acting_as(&user)
        .form([("ingredient_id", ingredient_id.as_str()), ("quantity", "0.25")])
        .await
        .assert_redirect_to(&path);
    app.get(&path).acting_as(&user).await.assert_ok().assert_see("2500");
    app.post(&path)
        .acting_as(&user)
        .form([("ingredient_id", ingredient_id.as_str()), ("quantity", "1")])
        .await
        .assert_invalid(&["ingredient_id"]);
    assert_eq!(MenuIngredient::query().count().await?, 1);
    let line = MenuIngredient::query().first().await?.expect("line");
    app.post(&format!("{path}/{}", line.id))
        .acting_as(&user)
        .form([("quantity", "0.5")])
        .await
        .assert_redirect_to(&path);
    app.get(&path).acting_as(&user).await.assert_ok().assert_see("5000");
    app.post(&format!("/ingredients/{}", ingredient.id))
        .acting_as(&user)
        .form([
            ("name", "Tepung"),
            ("kind", "Bahan"),
            ("unit", "kg"),
            ("unit_price", "20000"),
        ])
        .await
        .assert_redirect_to("/ingredients");
    app.get(&path).acting_as(&user).await.assert_ok().assert_see("10000");
    app.post(&format!("{path}/{}/delete", line.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(&path);
    app.get(&path)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Belum tersedia");
    Ok(())
}
