use crate::models::User;
use crate::services::dashboard::{self, Dashboard};
use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::view::View;

#[laravel::query]
pub struct Filters {
    year: Option<i16>,
    month: Option<i8>,
}
fn valid(filters: Filters) -> (Option<i16>, Option<i8>) {
    (
        filters.year.filter(|y| (1990..=2100).contains(y)),
        filters.month.filter(|m| (1..=12).contains(m)),
    )
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<View> {
    let (year, month) = valid(filters);
    let dashboard = dashboard::calculate(year, month).await?;
    Ok(view(
        "dashboard",
        data! { username => &user.username, dashboard, year, month },
    ))
}

fn safe(value: &str) -> String {
    let start = value.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    if start.starts_with(['=', '+', '-', '@']) {
        format!("'{value}")
    } else {
        value.to_string()
    }
}
fn export_csv(data: &Dashboard, year: Option<i16>, month: Option<i8>) -> String {
    let mut writer = csv::Writer::from_writer(Vec::new());
    let mut row = |cells: Vec<String>| {
        let mut cells = cells;
        cells.resize(6, String::new());
        writer.write_record(&cells).expect("write to memory");
    };
    row(vec!["Ringkasan Dashboard".into()]);
    row(vec![
        "Periode penjualan".into(),
        format!(
            "{} / {}",
            year.map(|v| v.to_string()).unwrap_or_else(|| "Semua Tahun".into()),
            month.map(|v| v.to_string()).unwrap_or_else(|| "Semua Bulan".into())
        ),
    ]);
    row(vec!["Indikator".into(), "Nilai".into(), "Cakupan".into()]);
    for (name, value) in [
        ("Jumlah Menu", data.menu_count.to_string()),
        (
            "Rata-rata Untung (%)",
            data.average_margin
                .as_ref()
                .map(ToString::to_string)
                .unwrap_or_default(),
        ),
        ("Untung di Bawah Target", data.below_target.to_string()),
        ("Saran Harga Baru", data.recommendations.to_string()),
        (
            "Total Omzet (Rp)",
            data.revenue.as_ref().map(ToString::to_string).unwrap_or_default(),
        ),
        (
            "Total Laba (Rp)",
            data.profit.as_ref().map(ToString::to_string).unwrap_or_default(),
        ),
        ("Jumlah Terjual (porsi)", data.sold.to_string()),
        ("Paket Hemat Tersimpan", data.bundles.to_string()),
        ("Hitungan Promo Tersimpan", data.promotions.to_string()),
    ] {
        row(vec![name.into(), value, "Periode terpilih".into()]);
    }
    row(vec![]);
    row(vec![
        "Menu Paling Laris".into(),
        "Jumlah (porsi)".into(),
        "Cakupan".into(),
    ]);
    for item in &data.bestsellers {
        row(vec![
            safe(&item.name),
            item.quantity.to_string(),
            "Periode terpilih".into(),
        ]);
    }
    row(vec![]);
    row(vec![
        "Daftar menu yang perlu dicek".into(),
        "Margin (%)".into(),
        "Status".into(),
        "Cakupan".into(),
    ]);
    for item in &data.reviews {
        row(vec![
            safe(&item.name),
            item.margin.as_ref().map(ToString::to_string).unwrap_or_default(),
            item.reason.clone(),
            "Periode terpilih".into(),
        ]);
    }
    row(vec![]);
    row(vec!["Rincian Penjualan".into()]);
    row(vec![
        "Menu".into(),
        "Tanggal Laporan".into(),
        "Jumlah (porsi)".into(),
        "Harga Jual (Rp)".into(),
        "Omzet (Rp)".into(),
        "Catatan".into(),
    ]);
    for item in &data.sales {
        row(vec![
            safe(&item.name),
            item.date.to_string(),
            item.quantity.to_string(),
            item.price.as_ref().map(ToString::to_string).unwrap_or_default(),
            item.revenue.as_ref().map(ToString::to_string).unwrap_or_default(),
            safe(&item.notes),
        ]);
    }
    let bytes = writer.into_inner().expect("write to memory");
    format!("\u{feff}{}", String::from_utf8(bytes).expect("UTF-8 CSV"))
}

pub async fn export(Query(filters): Query<Filters>) -> laravel::Result<Response> {
    let (year, month) = valid(filters);
    let data = dashboard::calculate(year, month).await?;
    Ok(export_csv(&data, year, month).with_headers([
        ("content-type", "text/csv; charset=UTF-8"),
        ("content-disposition", "attachment; filename=ringkasan-penjualan.csv"),
    ]))
}
