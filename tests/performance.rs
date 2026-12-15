use app::models::{Category, Menu, User};
use app::services::performance::classify;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[test]
fn performance_thresholds_handle_unrated_and_ranked_sales() {
    assert_eq!(classify(0, 0, 0.0).0, "unrated");
    assert_eq!(classify(100, 100, 50.0).0, "high");
    assert_eq!(classify(40, 100, 50.0).0, "medium");
    assert_eq!(classify(10, 100, 50.0).0, "low");
}

#[laravel::test]
async fn performance_filters_period_and_uses_current_prices(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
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
    let id = menu.id.to_string();
    app.post("/sales")
        .acting_as(&user)
        .form([("menu_id", id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "7")])
        .await
        .assert_redirect_to("/sales");
    app.get("/performance?start_date=2026-12-01&end_date=2026-12-31&search=Roti&status=medium")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Roti")
        .assert_see("20000")
        .assert_see("Sedang");
    app.get("/performance?start_date=2026-11-01&end_date=2026-11-30&status=unrated")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Roti")
        .assert_see("Belum Dinilai");
    Ok(())
}
