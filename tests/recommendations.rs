use app::models::{Category, Menu, PriceHistory, Recommendation, SawResult, SawRun, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;
fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

#[laravel::test]
async fn recommendation_ignores_manual_price_and_applies_saved_value(app: Application) -> laravel::Result<()> {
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
        target_margin: d("50"),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let run = create!(SawRun {
        user_id: user.id,
        start_date: "2026-12-01".parse::<Date>().unwrap(),
        end_date: "2026-12-31".parse::<Date>().unwrap(),
        fingerprint: "test"
    })
    .await?;
    let result = create!(SawResult {
        saw_run_id: run.id,
        menu_id: menu.id,
        rank: 1,
        score: d("0.8"),
        status: "Sangat Direkomendasikan",
        cost_snapshot: d("100"),
        market_snapshot: d("0"),
        price_snapshot: d("200")
    })
    .await?;
    app.get("/recommendations")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Roti")
        .assert_see("200");
    app.post(&format!("/recommendations/{}/save", result.id))
        .acting_as(&user)
        .form([("price", "1")])
        .await
        .assert_redirect_to(&format!("/recommendations?run={}", run.id));
    let mut saved = Recommendation::query().first().await?.unwrap();
    assert_eq!(saved.price, d("200"));
    update!(saved { price: d("250") }).await?;
    app.post(&format!("/recommendations/{}/apply", result.id))
        .acting_as(&user)
        .form([("price", "1")])
        .await
        .assert_redirect_to(&format!("/recommendations?run={}", run.id));
    assert_eq!(Menu::find_or_fail(menu.id).await?.selling_price, d("250"));
    assert_eq!(Recommendation::find_or_fail(saved.id).await?.price, d("250"));
    assert!(Recommendation::find_or_fail(saved.id).await?.applied_at.is_some());
    assert_eq!(PriceHistory::query().count().await?, 1);
    assert_eq!(SawResult::find_or_fail(result.id).await?.cost_snapshot, d("100"));
    Ok(())
}
