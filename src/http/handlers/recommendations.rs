use crate::models::{Menu, PriceHistory, Recommendation, SawResult, SawRun, User};
use crate::services::pricing;
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::pagination::{self, Paginator};
use laravel::prelude::*;
use laravel::view::View;
use serde::Serialize;

#[laravel::query]
pub struct Filters {
    run: Option<u64>,
    search: Option<String>,
    status: Option<String>,
    per_page: Option<u64>,
}
#[derive(Clone, Serialize)]
struct Row {
    id: u64,
    name: String,
    rank: i32,
    score: String,
    status: String,
    cost: Decimal,
    market: Decimal,
    current: Decimal,
    recommended: Decimal,
    saved: bool,
    applied: bool,
}
fn suggested(result: &SawResult, menu: &Menu) -> Decimal {
    pricing::recommended_price(Some(&result.cost_snapshot), &menu.target_margin)
        .unwrap_or_else(|| result.price_snapshot.clone())
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<View> {
    let runs = SawRun::query().order_by(SawRun::id.desc()).get().await?;
    let selected_run = filters.run.or_else(|| runs.first().map(|r| r.id));
    let search = filters.search.unwrap_or_default().trim().to_lowercase();
    let status = filters.status.unwrap_or_default();
    let per_page = filters
        .per_page
        .filter(|n| [3, 5, 7, 10, 20, 50].contains(n))
        .unwrap_or(20);
    let mut rows = Vec::new();
    if let Some(run_id) = selected_run {
        let results = SawResult::query()
            .filter(SawResult::saw_run_id.eq(run_id))
            .order_by(SawResult::rank)
            .get()
            .await?;
        for result in results {
            let menu = Menu::find_or_fail(result.menu_id).await?;
            if !search.is_empty() && !menu.name.to_lowercase().contains(&search) {
                continue;
            }
            if !status.is_empty() && result.status != status {
                continue;
            }
            let saved = Recommendation::query()
                .filter(Recommendation::saw_result_id.eq(result.id))
                .first()
                .await?;
            let recommended = saved
                .as_ref()
                .map(|r| r.price.clone())
                .unwrap_or_else(|| suggested(&result, &menu));
            let score: f64 = result.score.to_string().parse().expect("finite score");
            rows.push(Row {
                id: result.id,
                name: menu.name,
                rank: result.rank,
                score: format!("{score:.3}"),
                status: result.status,
                cost: result.cost_snapshot,
                market: result.market_snapshot,
                current: result.price_snapshot,
                recommended,
                saved: saved.is_some(),
                applied: saved.is_some_and(|r| r.applied_at.is_some()),
            });
        }
    }
    let total = rows.len() as u64;
    let page = pagination::current_page().max(1);
    let offset = page.saturating_sub(1).saturating_mul(per_page) as usize;
    let items = rows.into_iter().skip(offset).take(per_page as usize).collect();
    let rows = Paginator::new(items, total, per_page, page).with_query_string();
    Ok(view(
        "recommendations",
        data! { runs, selected_run, search, status, per_page, rows },
    ))
}

pub async fn save(saw_result: SawResult) -> laravel::Result<Redirect> {
    let menu = Menu::find_or_fail(saw_result.menu_id).await?;
    let price = suggested(&saw_result, &menu);
    let recommendation = Recommendation::first_or_create(
        Recommendation::saw_result_id.eq(saw_result.id),
        create!(Recommendation {
            saw_result_id: saw_result.id,
            price: &price,
            applied_at: None::<laravel::time::Timestamp>
        }),
    )
    .await?;
    let mut recommendation = recommendation;
    update!(recommendation { price: &price }).await?;
    Ok(Redirect::to(format!("/recommendations?run={}", saw_result.saw_run_id)))
}

pub async fn apply(Authenticated(user): Authenticated<User>, saw_result: SawResult) -> laravel::Result<Redirect> {
    let mut menu = Menu::find_or_fail(saw_result.menu_id).await?;
    if menu.deleted_at.is_some() {
        return Err(laravel::abort(404).into());
    }
    let price = suggested(&saw_result, &menu);
    db::transaction(async |_| {
        let mut recommendation = Recommendation::first_or_create(
            Recommendation::saw_result_id.eq(saw_result.id),
            create!(Recommendation {
                saw_result_id: saw_result.id,
                price: &price,
                applied_at: None::<laravel::time::Timestamp>
            }),
        )
        .await?;
        let old = menu.selling_price.clone();
        let new = recommendation.price.clone();
        update!(recommendation {
            applied_at: laravel::now()
        })
        .await?;
        update!(menu { selling_price: &new }).await?;
        if (&new - &old).abs() >= "0.01".parse::<Decimal>().expect("constant") {
            create!(PriceHistory {
                menu_id: menu.id,
                user_id: user.id,
                old_price: old.round(2),
                new_price: new.round(2),
                source: "rekomendasi",
                changed_at: laravel::now()
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::to(format!("/recommendations?run={}", saw_result.saw_run_id)))
}
