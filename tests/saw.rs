use app::models::{Category, Criterion, Ingredient, Menu, MenuIngredient, SawDetail, SawResult, SawRun, User};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
fn d(value: &str) -> Decimal {
    value.parse().unwrap()
}

#[laravel::test]
async fn saw_requires_two_complete_menus_and_criteria(app: Application) -> laravel::Result<()> {
    app.get("/saw").await.assert_redirect_to("/login");
    let user = create!(User::factory() { password: "password" }).await?;
    app.post("/saw")
        .acting_as(&user)
        .form([("start_date", "2026-12-01"), ("end_date", "2026-12-31")])
        .await
        .assert_invalid(&["calculation"]);
    create!(Criterion {
        name: "HPP",
        kind: "cost",
        weight: 3
    })
    .await?;
    app.post("/saw")
        .acting_as(&user)
        .form([("start_date", "2026-12-01"), ("end_date", "2026-12-31")])
        .await
        .assert_invalid(&["calculation"]);
    assert_eq!(SawRun::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn saw_stores_matrix_and_reuses_unchanged_results(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let criterion = create!(Criterion {
        name: "HPP",
        kind: "cost",
        weight: 3
    })
    .await?;
    let mut ingredient = create!(Ingredient {
        name: "Tepung",
        kind: "Bahan",
        unit: "kg",
        unit_price: d("100"),
        supplier: None::<String>
    })
    .await?;
    for (name, quantity) in [("A", "1"), ("B", "2")] {
        let menu = create!(Menu {
            name,
            category_id: category.id,
            selling_price: d("500"),
            target_margin: d("30"),
            deleted_at: None::<laravel::time::Timestamp>
        })
        .await?;
        create!(MenuIngredient {
            menu_id: menu.id,
            ingredient_id: ingredient.id,
            quantity: d(quantity)
        })
        .await?;
    }
    app.post("/saw")
        .acting_as(&user)
        .form([("start_date", "2026-12-01"), ("end_date", "2026-12-31")])
        .await
        .assert_redirect();
    let run = SawRun::query().first().await?.expect("run");
    assert_eq!(SawRun::query().count().await?, 1);
    assert_eq!(SawResult::query().count().await?, 2);
    assert_eq!(SawDetail::query().count().await?, 2);
    let winner = SawResult::query().order_by(SawResult::rank).first().await?.unwrap();
    assert_eq!(winner.score, d("1"));
    assert_eq!(winner.cost_snapshot, d("100"));
    app.get(&format!("/saw/{}", run.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("1.000")
        .assert_see("data pembanding belum tercatat");
    app.post("/saw")
        .acting_as(&user)
        .form([("start_date", "2026-12-01"), ("end_date", "2026-12-31")])
        .await
        .assert_redirect_to(&format!("/saw/{}", run.id));
    assert_eq!(SawRun::query().count().await?, 1);
    app.post(&format!("/criteria/{}/delete", criterion.id))
        .acting_as(&user)
        .await
        .assert_invalid(&["criterion"]);
    update!(ingredient { unit_price: d("200") }).await?;
    app.post("/saw")
        .acting_as(&user)
        .form([("start_date", "2026-12-01"), ("end_date", "2026-12-31")])
        .await
        .assert_redirect();
    assert_eq!(SawRun::query().count().await?, 2);
    assert_eq!(SawResult::find_or_fail(winner.id).await?.cost_snapshot, d("100"));
    Ok(())
}
