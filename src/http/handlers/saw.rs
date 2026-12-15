use crate::models::{Menu, Sale, SawDetail, SawResult, SawRun, User};
use crate::services::saw;
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{civil::Date, today};
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;
use sha2::{Digest, Sha256};

#[laravel::input]
#[validate(authenticated)]
pub struct SawInput {
    start_date: Option<Date>,
    end_date: Option<Date>,
}

#[derive(Serialize)]
struct ResultView {
    id: u64,
    name: String,
    rank: i32,
    score: String,
    status: String,
    cost: Decimal,
    market: Decimal,
    price: Decimal,
    market_missing: bool,
    details: Vec<DetailView>,
}

#[derive(Serialize)]
struct DetailView {
    criterion_name: String,
    weight: i32,
    raw_value: Decimal,
    normalized: String,
    weighted: String,
}
fn display_score(value: &Decimal) -> String {
    let value: f64 = value.to_string().parse().expect("finite decimal");
    format!("{value:.3}")
}

fn decimal(value: f64, scale: usize) -> Decimal {
    format!("{value:.scale$}").parse().expect("finite number")
}

pub async fn index() -> laravel::Result<View> {
    let runs = SawRun::query().order_by(SawRun::id.desc()).get().await?;
    Ok(view("saw", data! { runs }))
}

pub async fn run(Authenticated(user): Authenticated<User>, form: Valid<SawInput>) -> laravel::Result<Redirect> {
    let first = Sale::query()
        .order_by(Sale::sold_on)
        .first()
        .await?
        .map(|s| s.sold_on)
        .unwrap_or_else(today);
    let last = Sale::query()
        .order_by(Sale::sold_on.desc())
        .first()
        .await?
        .map(|s| s.sold_on)
        .unwrap_or_else(today);
    let mut start = form.start_date.unwrap_or(first);
    let mut end = form.end_date.unwrap_or(last);
    if start > end {
        std::mem::swap(&mut start, &mut end);
    }
    let rankings = match saw::prepare(start, end).await? {
        Ok(result) => result,
        Err(message) => invalid!(calculation => message),
    };
    let comparable: Vec<_> = rankings.iter().map(|r| serde_json::json!({"menu_id":r.menu_id,"cost":r.cost,"market":r.market,"price":r.price,"rank":r.rank,"score":r.score,"status":r.status,"details":r.details})).collect();
    let fingerprint = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&comparable).expect("serializable rankings"))
    );
    if let Some(latest) = SawRun::query().order_by(SawRun::id.desc()).first().await? {
        if latest.fingerprint == fingerprint {
            return Ok(Redirect::to(format!("/saw/{}", latest.id)));
        }
    }
    let run_id = db::transaction(async |_| {
        let run = create!(SawRun {
            user_id: user.id,
            start_date: start,
            end_date: end,
            fingerprint: &fingerprint
        })
        .await?;
        for row in rankings {
            let result = create!(SawResult {
                saw_run_id: run.id,
                menu_id: row.menu_id,
                rank: row.rank,
                score: decimal(row.score, 6),
                status: &row.status,
                cost_snapshot: decimal(row.cost, 2),
                market_snapshot: decimal(row.market, 2),
                price_snapshot: decimal(row.price, 2)
            })
            .await?;
            for detail in row.details {
                create!(SawDetail {
                    saw_result_id: result.id,
                    criterion_id: detail.criterion_id,
                    criterion_name: &detail.name,
                    kind: &detail.kind,
                    weight: detail.weight,
                    raw_value: decimal(detail.raw, 2),
                    normalized: decimal(detail.normalized, 6),
                    weighted: decimal(detail.weighted, 6)
                })
                .await?;
            }
        }
        Ok(run.id)
    })
    .await?;
    Ok(Redirect::to(format!("/saw/{run_id}")))
}

pub async fn show(saw_run: SawRun) -> laravel::Result<View> {
    let results = SawResult::query()
        .filter(SawResult::saw_run_id.eq(saw_run.id))
        .order_by(SawResult::rank)
        .paginate(5)
        .await?
        .with_query_string();
    let mut rows = Vec::new();
    for result in results.items() {
        let menu = Menu::find_or_fail(result.menu_id).await?;
        let details = SawDetail::query()
            .filter(SawDetail::saw_result_id.eq(result.id))
            .order_by(SawDetail::id)
            .get()
            .await?
            .into_iter()
            .map(|d| DetailView {
                criterion_name: d.criterion_name,
                weight: d.weight,
                raw_value: d.raw_value,
                normalized: display_score(&d.normalized),
                weighted: display_score(&d.weighted),
            })
            .collect();
        let score: f64 = result.score.to_string().parse().expect("finite decimal");
        rows.push(ResultView {
            id: result.id,
            name: menu.name,
            rank: result.rank,
            score: format!("{score:.3}"),
            status: result.status.clone(),
            cost: result.cost_snapshot.clone(),
            market: result.market_snapshot.clone(),
            price: result.price_snapshot.clone(),
            market_missing: result.market_snapshot == Decimal::from(0),
            details,
        });
    }
    Ok(view("saw-results", data! { saw_run, results, rows }))
}
