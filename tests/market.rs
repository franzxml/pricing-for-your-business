use app::models::{Category, MarketPrice, Menu, User};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn market_price_can_be_created_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: "10000".parse::<Decimal>().unwrap(),
        target_margin: "30".parse::<Decimal>().unwrap(),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let id = menu.id.to_string();
    app.post("/market")
        .acting_as(&user)
        .form([
            ("menu_id", id.as_str()),
            ("competitor", "Toko Sebelah"),
            ("price", "12000"),
            ("observed_on", "2026-12-01"),
        ])
        .await
        .assert_redirect_to("/market");
    let record = MarketPrice::query().first().await?.expect("created");
    app.get("/market")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Roti")
        .assert_see("Toko Sebelah");
    app.get(&format!("/market/{}/edit", record.id))
        .acting_as(&user)
        .await
        .assert_ok();
    app.post(&format!("/market/{}", record.id))
        .acting_as(&user)
        .form([
            ("menu_id", id.as_str()),
            ("competitor", "Warung"),
            ("price", "13000"),
            ("observed_on", "2026-12-02"),
        ])
        .await
        .assert_redirect_to("/market");
    assert_eq!(MarketPrice::find_or_fail(record.id).await?.competitor, "Warung");
    app.post(&format!("/market/{}/delete", record.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/market");
    assert_eq!(MarketPrice::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn market_requires_authentication_positive_price_and_valid_date(app: Application) -> laravel::Result<()> {
    app.get("/market").await.assert_redirect_to("/login");
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: "10000".parse::<Decimal>().unwrap(),
        target_margin: "30".parse::<Decimal>().unwrap(),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let id = menu.id.to_string();
    app.post("/market")
        .acting_as(&user)
        .form([
            ("menu_id", id.as_str()),
            ("competitor", "Toko"),
            ("price", "0"),
            ("observed_on", "2026-12-01"),
        ])
        .await
        .assert_invalid(&["price"]);
    app.post("/market")
        .acting_as(&user)
        .form([
            ("menu_id", id.as_str()),
            ("competitor", "Toko"),
            ("price", "1"),
            ("observed_on", "invalid"),
        ])
        .await
        .assert_invalid(&["observed_on"]);
    assert_eq!(MarketPrice::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn market_average_includes_observations_and_excludes_archived_menus(app: Application) -> laravel::Result<()> {
    use laravel::model::update;
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let mut menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: "10000".parse::<Decimal>().unwrap(),
        target_margin: "30".parse::<Decimal>().unwrap(),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let id = menu.id.to_string();
    for price in ["10000", "14000"] {
        app.post("/market")
            .acting_as(&user)
            .form([
                ("menu_id", id.as_str()),
                ("competitor", "Toko"),
                ("price", price),
                ("observed_on", "2026-12-01"),
            ])
            .await
            .assert_redirect_to("/market");
    }
    app.get("/market")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("12000")
        .assert_see("2 data");
    update!(menu {
        deleted_at: laravel::now()
    })
    .await?;
    app.get("/market")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see("Toko")
        .assert_see("Belum ada harga pasar");
    Ok(())
}
