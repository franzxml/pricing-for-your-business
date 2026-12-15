use crate::models::Sale;
use crate::services::performance;
use laravel::pagination::{self, Paginator};
use laravel::prelude::*;
use laravel::time::{civil::Date, today};
use laravel::view::View;

#[laravel::query]
pub struct Filters {
    start_date: Option<Date>,
    end_date: Option<Date>,
    search: Option<String>,
    status: Option<String>,
    per_page: Option<u64>,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<View> {
    let latest = Sale::query()
        .order_by(Sale::sold_on.desc())
        .first()
        .await?
        .map(|s| s.sold_on)
        .unwrap_or_else(today);
    let first_day: Date = format!("{}-01", &latest.to_string()[..7])
        .parse()
        .expect("valid first day");
    let mut start = filters.start_date.unwrap_or(first_day);
    let mut end = filters.end_date.unwrap_or(latest);
    if start > end {
        std::mem::swap(&mut start, &mut end);
    }
    let search = filters.search.unwrap_or_default().trim().to_string();
    let status = filters.status.unwrap_or_default();
    let per_page = filters
        .per_page
        .filter(|n| [3, 5, 7, 10, 20, 50].contains(n))
        .unwrap_or(20);
    let needle = search.to_lowercase();
    let rows = performance::rows(start, end)
        .await?
        .into_iter()
        .filter(|row| {
            (needle.is_empty()
                || row.name.to_lowercase().contains(&needle)
                || row.category.to_lowercase().contains(&needle)
                || row.status.to_lowercase().contains(&needle))
                && (status.is_empty() || row.status_key == status)
        })
        .collect::<Vec<_>>();
    let total = rows.len() as u64;
    let page = pagination::current_page().max(1);
    let offset = page.saturating_sub(1).saturating_mul(per_page) as usize;
    let items = rows.into_iter().skip(offset).take(per_page as usize).collect();
    let rows = Paginator::new(items, total, per_page, page).with_query_string();
    Ok(view(
        "performance",
        data! { rows, start, end, search, status, per_page },
    ))
}
