use app::models::{Category, Ingredient, Menu, MenuIngredient, Sale, SaleChange, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

#[laravel::test]
async fn sale_snapshots_survive_later_price_changes_and_quantity_corrections(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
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
    let mut menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: d("20000"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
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
        .form([("menu_id", id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "2")])
        .await
        .assert_redirect_to("/sales");
    app.get("/sales").acting_as(&user).await.assert_ok().assert_see("Roti");
    let sale = Sale::query().first().await?.expect("sale");
    assert_eq!(sale.recorded_price, Some(d("20000")));
    assert_eq!(sale.recorded_cost, Some(d("5000")));
    update!(menu {
        selling_price: d("30000")
    })
    .await?;
    update!(ingredient { unit_price: d("20000") }).await?;
    app.post(&format!("/sales/{}", sale.id))
        .acting_as(&user)
        .form([
            ("menu_id", id.as_str()),
            ("sold_on", "2026-12-02"),
            ("quantity", "3"),
            ("notes", "koreksi"),
        ])
        .await
        .assert_redirect_to("/sales");
    let corrected = Sale::find_or_fail(sale.id).await?;
    assert_eq!(corrected.recorded_price, Some(d("20000")));
    assert_eq!(corrected.recorded_cost, Some(d("5000")));
    assert_eq!(corrected.quantity, 3);
    assert_eq!(SaleChange::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn correction_to_existing_destination_keeps_destination_snapshot(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let a = create!(Menu {
        name: "A",
        category_id: category.id,
        selling_price: d("100"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let mut b = create!(Menu {
        name: "B",
        category_id: category.id,
        selling_price: d("200"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    for menu in [&a, &b] {
        let id = menu.id.to_string();
        app.post("/sales")
            .acting_as(&user)
            .form([("menu_id", id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "2")])
            .await
            .assert_redirect_to("/sales");
    }
    let source = Sale::query().filter(Sale::menu_id.eq(a.id)).first().await?.unwrap();
    update!(b {
        selling_price: d("999")
    })
    .await?;
    let b_id = b.id.to_string();
    app.post(&format!("/sales/{}", source.id))
        .acting_as(&user)
        .form([("menu_id", b_id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "7")])
        .await
        .assert_redirect_to("/sales");
    let target = Sale::query().first().await?.unwrap();
    assert_eq!(Sale::query().count().await?, 1);
    assert_eq!(target.recorded_price, Some(d("200")));
    assert_eq!(target.recorded_cost, None);
    assert_eq!(target.quantity, 7);
    Ok(())
}

#[laravel::test]
async fn sales_reject_guests_and_invalid_quantity(app: Application) -> laravel::Result<()> {
    app.get("/sales").await.assert_redirect_to("/login");
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: d("100"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let id = menu.id.to_string();
    app.post("/sales")
        .acting_as(&user)
        .form([("menu_id", id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "0")])
        .await
        .assert_invalid(&["quantity"]);
    assert_eq!(Sale::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn correction_to_different_menu_refreshes_price_snapshot(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let a = create!(Menu {
        name: "A",
        category_id: category.id,
        selling_price: d("100"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let b = create!(Menu {
        name: "B",
        category_id: category.id,
        selling_price: d("300"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let a_id = a.id.to_string();
    app.post("/sales")
        .acting_as(&user)
        .form([("menu_id", a_id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "2")])
        .await
        .assert_redirect_to("/sales");
    let sale = Sale::query().first().await?.unwrap();
    let b_id = b.id.to_string();
    app.post(&format!("/sales/{}", sale.id))
        .acting_as(&user)
        .form([("menu_id", b_id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "2")])
        .await
        .assert_redirect_to("/sales");
    let corrected = Sale::find_or_fail(sale.id).await?;
    assert_eq!(corrected.menu_id, b.id);
    assert_eq!(corrected.recorded_price, Some(d("300")));
    assert_eq!(corrected.recorded_cost, None);
    Ok(())
}

#[laravel::test]
async fn batch_adds_multiple_menus_to_existing_date_and_keeps_original_snapshot(
    app: Application,
) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let mut a = create!(Menu {
        name: "A",
        category_id: category.id,
        selling_price: d("100"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let b = create!(Menu {
        name: "B",
        category_id: category.id,
        selling_price: d("200"),
        target_margin: d("30"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let a_id = a.id.to_string();
    let b_id = b.id.to_string();
    app.post("/sales")
        .acting_as(&user)
        .form([("menu_id", a_id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "2")])
        .await
        .assert_redirect_to("/sales");
    update!(a {
        selling_price: d("300")
    })
    .await?;
    app.post("/sales/batch")
        .acting_as(&user)
        .form([
            ("sold_on", "2026-12-01"),
            ("items[0][menu_id]", a_id.as_str()),
            ("items[0][quantity]", "3"),
            ("items[1][menu_id]", b_id.as_str()),
            ("items[1][quantity]", "4"),
        ])
        .await
        .assert_redirect_to("/sales");
    let first = Sale::query().filter(Sale::menu_id.eq(a.id)).first().await?.unwrap();
    assert_eq!(first.recorded_price, Some(d("100")));
    assert_eq!(first.quantity, 3);
    assert_eq!(Sale::query().count().await?, 2);
    assert_eq!(SaleChange::query().count().await?, 1);
    Ok(())
}
