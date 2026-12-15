use crate::models::{Criterion, SawDetail};
use laravel::model::{FoundOrCreated, create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

#[laravel::input]
#[validate(authenticated)]
pub struct CriterionInput {
    #[validate(required, one_of("HPP", "Harga Pasar", "Margin", "Penjualan", "Harga Jual"))]
    name: String,
    #[validate(required, min_value(1), max_value(5))]
    weight: i32,
}

#[derive(Serialize)]
struct CriterionRow {
    id: u64,
    name: String,
    kind: String,
    weight: i32,
    percent: String,
}
fn kind(name: &str) -> &'static str {
    if matches!(name, "Margin" | "Penjualan") {
        "benefit"
    } else {
        "cost"
    }
}

pub async fn index() -> laravel::Result<View> {
    let criteria = Criterion::query().order_by(Criterion::id).get().await?;
    let total: i32 = criteria.iter().map(|c| c.weight).sum();
    let rows: Vec<CriterionRow> = criteria
        .into_iter()
        .map(|c| CriterionRow {
            id: c.id,
            name: c.name,
            kind: c.kind,
            weight: c.weight,
            percent: if total > 0 {
                format!("{:.2}", f64::from(c.weight) * 100.0 / f64::from(total))
            } else {
                "0.00".into()
            },
        })
        .collect();
    Ok(view("criteria", data! { rows, total }))
}

pub async fn store(form: Valid<CriterionInput>) -> laravel::Result<Redirect> {
    let result = Criterion::first_or_create(
        Criterion::name.eq(&form.name),
        create!(Criterion {
            name: &form.name,
            kind: kind(&form.name),
            weight: form.weight
        }),
    )
    .found_or_created()
    .await?;
    if matches!(result, FoundOrCreated::Found(_)) {
        invalid!(name => "Kriteria sudah ada.");
    }
    Ok(Redirect::to("/criteria"))
}

pub async fn update(mut criterion: Criterion, form: Valid<CriterionInput>) -> laravel::Result<Redirect> {
    if Criterion::query()
        .filter(Criterion::name.eq(&form.name) & Criterion::id.ne(criterion.id))
        .exists()
        .await?
    {
        invalid!(name => "Kriteria sudah ada.");
    }
    update!(criterion {
        name: &form.name,
        kind: kind(&form.name),
        weight: form.weight
    })
    .await?;
    Ok(Redirect::to("/criteria"))
}

pub async fn destroy(criterion: Criterion) -> laravel::Result<Redirect> {
    if SawDetail::query()
        .filter(SawDetail::criterion_id.eq(criterion.id))
        .exists()
        .await?
    {
        invalid!(criterion => "Kriteria digunakan dalam riwayat perhitungan.");
    }
    criterion.delete().await?;
    Ok(Redirect::to("/criteria"))
}
