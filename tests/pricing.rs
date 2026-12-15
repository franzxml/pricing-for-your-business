use app::services::pricing::{actual_margin, recommended_price};
use laravel::numeric::Decimal;

fn d(value: &str) -> Decimal {
    value.parse().expect("decimal")
}

#[test]
fn margin_and_recommendation_handle_missing_zero_and_limits() {
    assert_eq!(actual_margin(None, &d("100")), None);
    assert_eq!(actual_margin(Some(&d("50")), &d("0")), None);
    assert_eq!(actual_margin(Some(&d("50")), &d("100")), Some(d("50")));
    assert_eq!(actual_margin(Some(&d("120")), &d("100")), Some(d("-20")));
    assert_eq!(recommended_price(None, &d("30")), None);
    assert_eq!(recommended_price(Some(&d("70")), &d("30")), Some(d("100")));
    assert_eq!(recommended_price(Some(&d("70")), &d("100")), None);
}

#[laravel::test]
async fn pricing_page_uses_current_cost_and_stored_price(app: laravel::Application) -> laravel::Result<()> {
    use app::models::{Category, Ingredient, Menu, MenuIngredient, User};
    use laravel::model::create;
    use laravel::testing::MakesHttpRequests;
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let ingredient = create!(Ingredient {
        name: "Tepung",
        kind: "Bahan",
        unit: "kg",
        unit_price: d("10000"),
        supplier: None::<String>
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: d("20000"),
        target_margin: d("50"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    create!(MenuIngredient {
        menu_id: menu.id,
        ingredient_id: ingredient.id,
        quantity: d("1")
    })
    .await?;
    app.get("/pricing")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Roti")
        .assert_see("50.00%");
    Ok(())
}
