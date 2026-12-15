use crate::models::{Category, Ingredient, Menu, Sale, User};
use crate::services::csv_import::{Table, category_hash, clean, date, money, spreadsheet};
use crate::services::pricing;
use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use std::collections::{BTreeMap, HashMap, HashSet};

#[laravel::input]
#[validate(authenticated)]
pub struct CsvUpload {
    #[validate(required, extensions("csv"), max_kilobytes(2048))]
    file: UploadedFile,
}

pub async fn menu_sample() -> Response {
    "\u{feff}nama_menu,kategori_menu,harga_jual,target_margin\nNasi Goreng,Makanan,20000,30\n".with_headers([
        ("content-type", "text/csv; charset=UTF-8"),
        ("content-disposition", "attachment; filename=contoh-menu.csv"),
    ])
}
pub async fn ingredient_sample() -> Response {
    "\u{feff}nama_bahan,jenis,satuan,harga_satuan,nama_supplier\nTepung,Bahan Utama,kg,12000,Pasar\n".with_headers([
        ("content-type", "text/csv; charset=UTF-8"),
        ("content-disposition", "attachment; filename=contoh-bahan.csv"),
    ])
}

pub async fn menus(form: Valid<CsvUpload>) -> laravel::Result<Redirect> {
    let bytes = form.file.bytes().await?;
    let table = match Table::parse(&bytes) {
        Ok(table) => table,
        Err(message) => invalid!(file => message),
    };
    let name = table.column(&["nama_menu", "nama", "name", "menu"], 0);
    let category = table.column(&["kategori_menu", "kategori", "category"], 1);
    let price = table.column(&["harga_jual", "harga", "price"], 2);
    let margin = table.column(&["target_margin", "margin"], 3);
    let mut names: HashSet<String> = Menu::query()
        .get()
        .await?
        .iter()
        .map(|m| m.name.trim().to_lowercase())
        .collect();
    let (ok, skipped, failed) = db::transaction(async |_| {
        let (mut ok, mut skipped, mut failed) = (0, 0, 0);
        for row in table.rows {
            let get = |i| row.get(i).map(String::as_str).unwrap_or("");
            let menu_name = clean(get(name));
            let category_name = clean(get(category));
            let amount = money(get(price));
            let target = if get(margin).trim().is_empty() {
                Some(Decimal::from(30))
            } else {
                get(margin).trim().replace(',', ".").parse::<Decimal>().ok()
            };
            let valid = !menu_name.is_empty()
                && menu_name.chars().count() <= 100
                && !category_name.is_empty()
                && category_name.chars().count() <= 100;
            let (Some(amount), Some(target)) = (amount, target) else {
                failed += 1;
                continue;
            };
            if !valid || target < Decimal::from(0) || target >= Decimal::from(100) {
                failed += 1;
                continue;
            }
            if names.contains(&menu_name.to_lowercase()) {
                skipped += 1;
                continue;
            }
            let hash = category_hash(&category_name);
            let cat = Category::first_or_create(
                Category::normalized_hash.eq(&hash),
                create!(Category {
                    name: &category_name,
                    normalized_hash: &hash
                }),
            )
            .await?;
            create!(Menu {
                name: &menu_name,
                category_id: cat.id,
                selling_price: amount,
                target_margin: target.round(2),
                deleted_at: None::<laravel::time::Timestamp>
            })
            .await?;
            names.insert(menu_name.to_lowercase());
            ok += 1;
        }
        Ok((ok, skipped, failed))
    })
    .await?;
    Ok(Redirect::to("/menu").with(
        "import_message",
        format!("{ok} menu ditambahkan, {skipped} duplikat, {failed} baris gagal."),
    ))
}

pub async fn ingredients(form: Valid<CsvUpload>) -> laravel::Result<Redirect> {
    let bytes = form.file.bytes().await?;
    let table = match Table::parse(&bytes) {
        Ok(table) => table,
        Err(message) => invalid!(file => message),
    };
    let name = table.column(&["nama_bahan", "nama", "name"], 0);
    let kind = table.column(&["jenis", "jenis_bahan", "type"], 1);
    let unit = table.column(&["satuan", "unit"], 2);
    let price = table.column(&["harga_satuan", "harga", "price"], 3);
    let supplier = table.column(&["nama_supplier", "pemasok", "supplier"], 4);
    let mut names: HashSet<String> = Ingredient::query()
        .get()
        .await?
        .iter()
        .map(|i| i.name.trim().to_lowercase())
        .collect();
    let (ok, skipped, failed) = db::transaction(async |_| {
        let (mut ok, mut skipped, mut failed) = (0, 0, 0);
        for row in table.rows {
            let get = |i| row.get(i).map(String::as_str).unwrap_or("");
            let item = clean(get(name));
            let kind = clean(get(kind));
            let unit = clean(get(unit));
            let supplier = clean(get(supplier));
            let Some(price) = money(get(price)) else {
                failed += 1;
                continue;
            };
            if item.is_empty()
                || item.chars().count() > 100
                || kind.is_empty()
                || kind.chars().count() > 50
                || unit.is_empty()
                || unit.chars().count() > 30
            {
                failed += 1;
                continue;
            }
            if names.contains(&item.to_lowercase()) {
                skipped += 1;
                continue;
            }
            let supplier: Option<String> = if supplier.is_empty() {
                None
            } else {
                Some(supplier.chars().take(150).collect())
            };
            create!(Ingredient {
                name: &item,
                kind: &kind,
                unit: &unit,
                unit_price: price,
                supplier
            })
            .await?;
            names.insert(item.to_lowercase());
            ok += 1;
        }
        Ok((ok, skipped, failed))
    })
    .await?;
    Ok(Redirect::to("/ingredients").with(
        "import_message",
        format!("{ok} bahan ditambahkan, {skipped} duplikat, {failed} baris gagal."),
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SalesUpload {
    #[validate(required, extensions("csv", "xlsx"), max_kilobytes(2048))]
    file: UploadedFile,
}

struct Group {
    menu: Menu,
    quantity: u32,
    amount: Decimal,
}

pub async fn sales(Authenticated(user): Authenticated<User>, form: Valid<SalesUpload>) -> laravel::Result<Redirect> {
    let extension = form
        .file
        .client_name()
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let bytes = form.file.bytes().await?;
    let table = match if extension == "xlsx" {
        spreadsheet(&bytes)
    } else {
        Table::parse(&bytes)
    } {
        Ok(table) => table,
        Err(message) => invalid!(file => message),
    };
    let required = ["tanggal_transaksi", "produk", "harga_item", "jumlah"];
    if required
        .iter()
        .any(|name| !table.headers.iter().any(|header| header == name))
    {
        invalid!(file => "Kolom wajib: tanggal_transaksi, produk, harga_item, jumlah.");
    }
    let date_col = table.column(&["tanggal_transaksi"], 0);
    let name_col = table.column(&["produk"], 1);
    let price_col = table.column(&["harga_item"], 2);
    let qty_col = table.column(&["jumlah"], 3);
    let menus = Menu::query().filter(Menu::deleted_at.is_null()).get().await?;
    let mut by_name: HashMap<String, Vec<Menu>> = HashMap::new();
    for menu in menus {
        by_name.entry(menu.name.trim().to_lowercase()).or_default().push(menu);
    }
    let mut groups: BTreeMap<(Date, u64), Group> = BTreeMap::new();
    let mut failed = 0usize;
    for row in table.rows {
        let get = |i| row.get(i).map(String::as_str).unwrap_or("");
        let parsed_date = date(get(date_col));
        let product = clean(get(name_col)).to_lowercase();
        let price = money(get(price_col));
        let quantity = get(qty_col)
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite() && *v >= 1.0 && *v <= u32::MAX as f64 && v.fract() == 0.0)
            .map(|v| v as u32);
        let matches = by_name.get(&product).filter(|m| m.len() == 1);
        let (Some(date), Some(price), Some(quantity), Some(matches)) = (parsed_date, price, quantity, matches) else {
            failed += 1;
            continue;
        };
        let menu = &matches[0];
        let entry = groups.entry((date, menu.id)).or_insert_with(|| Group {
            menu: menu.clone(),
            quantity: 0,
            amount: Decimal::from(0),
        });
        let Some(new_quantity) = entry.quantity.checked_add(quantity) else {
            failed += 1;
            continue;
        };
        entry.quantity = new_quantity;
        entry.amount = &entry.amount + &(price * Decimal::from(i64::from(quantity)));
    }
    let existing_dates: HashSet<Date> = Sale::query().get().await?.into_iter().map(|s| s.sold_on).collect();
    let mut skipped = HashSet::new();
    let count = db::transaction(async |_| {
        let mut count = 0usize;
        for ((sold_on, _), group) in groups {
            if existing_dates.contains(&sold_on) {
                skipped.insert(sold_on);
                continue;
            }
            let price = (&group.amount / Decimal::from(i64::from(group.quantity))).round(2);
            let cost = pricing::details(&group.menu).await?.1;
            create!(Sale {
                menu_id: group.menu.id,
                user_id: user.id,
                sold_on,
                quantity: group.quantity,
                notes: None::<String>,
                recorded_price: price,
                recorded_cost: cost
            })
            .await?;
            count += 1;
        }
        Ok(count)
    })
    .await?;
    Ok(Redirect::to("/sales").with(
        "import_message",
        format!(
            "{count} penjualan disimpan, {} tanggal dilewati, {failed} baris gagal.",
            skipped.len()
        ),
    ))
}
