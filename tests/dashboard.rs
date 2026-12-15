use app::models::{Category, Ingredient, Menu, MenuIngredient, Sale, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;
fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

#[laravel::test]
async fn dashboard_and_export_preserve_historical_snapshots_and_sanitize_csv(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let mut menu = create!(Menu {
        name: "=Roti",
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
        quantity: d("0.5")
    })
    .await?;
    let id = menu.id.to_string();
    app.post("/sales")
        .acting_as(&user)
        .form([
            ("menu_id", id.as_str()),
            ("sold_on", "2026-12-01"),
            ("quantity", "2"),
            ("notes", "+formula"),
        ])
        .await
        .assert_redirect_to("/sales");
    update!(menu {
        selling_price: d("30000")
    })
    .await?;
    update!(ingredient { unit_price: d("20000") }).await?;
    app.get("/dashboard?year=2026&month=12")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("40000")
        .assert_see("30000")
        .assert_see("=Roti");
    let export = app.get("/dashboard/export?year=2026&month=12").acting_as(&user).await;
    export.assert_ok().assert_header_contains("content-type", "text/csv");
    let text = export.text();
    assert!(text.starts_with('\u{feff}'));
    assert!(text.contains("'=Roti"));
    assert!(text.contains("'+formula"));
    assert!(text.contains("Rincian Penjualan"));
    Ok(())
}

#[laravel::test]
async fn missing_snapshot_makes_revenue_or_profit_unavailable(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: d("20000"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let mut sale = create!(Sale {
        menu_id: menu.id,
        user_id: user.id,
        sold_on: "2026-12-01".parse::<Date>().unwrap(),
        quantity: 1u32,
        notes: None::<String>,
        recorded_price: d("100"),
        recorded_cost: None::<Decimal>
    })
    .await?;
    app.get("/dashboard?year=2026&month=12")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Omzet: 100")
        .assert_see("Harga atau HPP belum lengkap");
    update!(sale {
        recorded_price: None::<Decimal>
    })
    .await?;
    app.get("/dashboard?year=2026&month=12")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Harga jual belum tercatat");
    app.get("/dashboard?year=2025&month=12")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Belum ada penjualan");
    Ok(())
}
