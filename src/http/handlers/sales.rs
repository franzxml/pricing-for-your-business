use crate::models::{Menu, Sale, SaleChange, User};
use crate::services::{pricing, sales};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

#[laravel::input]
#[validate(authenticated)]
pub struct SaleInput {
    #[validate(required, exists(Menu::id))]
    menu_id: u64,
    #[validate(required)]
    sold_on: Date,
    #[validate(required, min_value(1), max_value(1000000))]
    quantity: u32,
    #[validate(max_length(255))]
    notes: Option<String>,
}

pub async fn index() -> laravel::Result<View> {
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    let sales = Sale::query()
        .order_by(Sale::sold_on.desc())
        .order_by(Sale::id.desc())
        .paginate(20)
        .await?
        .with_query_string();
    Ok(view("sales", data! { menus, sales }))
}

pub async fn store(Authenticated(user): Authenticated<User>, form: Valid<SaleInput>) -> laravel::Result<Redirect> {
    let menu = Menu::find_or_fail(form.menu_id).await?;
    if menu.deleted_at.is_some() {
        return Err(laravel::abort(404).into());
    }
    db::transaction(async |_| sales::save_entry(user.id, &menu, form.sold_on, form.quantity, &form.notes).await)
        .await?;
    Ok(Redirect::to("/sales"))
}

pub async fn edit(sale: Sale) -> laravel::Result<View> {
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    Ok(view("sale-edit", data! { menus, sale }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut sale: Sale,
    form: Valid<SaleInput>,
) -> laravel::Result<Redirect> {
    let menu = Menu::find_or_fail(form.menu_id).await?;
    if menu.deleted_at.is_some() {
        return Err(laravel::abort(404).into());
    }
    db::transaction(async |_| {
        let existing = Sale::query()
            .filter(Sale::menu_id.eq(form.menu_id) & Sale::sold_on.eq(form.sold_on) & Sale::id.ne(sale.id))
            .first()
            .await?;
        if let Some(mut target) = existing {
            let old_quantity = target.quantity;
            update!(target {
                quantity: form.quantity,
                notes: &form.notes
            })
            .await?;
            if old_quantity != form.quantity {
                create!(SaleChange {
                    sale_id: target.id,
                    user_id: user.id,
                    old_quantity,
                    new_quantity: form.quantity
                })
                .await?;
            }
            sale.delete().await?;
        } else {
            let old_quantity = sale.quantity;
            if sale.menu_id != menu.id {
                let cost = pricing::details(&menu).await?.1;
                update!(sale {
                    menu_id: menu.id,
                    sold_on: form.sold_on,
                    quantity: form.quantity,
                    notes: &form.notes,
                    recorded_price: &menu.selling_price,
                    recorded_cost: &cost
                })
                .await?;
            } else {
                update!(sale {
                    sold_on: form.sold_on,
                    quantity: form.quantity,
                    notes: &form.notes
                })
                .await?;
            }
            if old_quantity != form.quantity {
                create!(SaleChange {
                    sale_id: sale.id,
                    user_id: user.id,
                    old_quantity,
                    new_quantity: form.quantity
                })
                .await?;
            }
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/sales"))
}

pub async fn destroy(sale: Sale) -> laravel::Result<Redirect> {
    sale.delete().await?;
    Ok(Redirect::to("/sales"))
}

#[derive(serde::Deserialize, laravel::validation::Validate)]
pub struct BatchItem {
    menu_id: u64,
    quantity: Option<u32>,
    notes: Option<String>,
}
#[laravel::input]
#[validate(authenticated)]
pub struct BatchInput {
    #[validate(required)]
    sold_on: Date,
    #[serde(default)]
    items: Vec<BatchItem>,
}

pub async fn batch(Authenticated(user): Authenticated<User>, form: Valid<BatchInput>) -> laravel::Result<Redirect> {
    use laravel::validation::invalid;
    let mut entries = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for item in &form.items {
        let Some(quantity) = item.quantity.filter(|q| *q > 0) else {
            continue;
        };
        if quantity > 1000000
            || item.notes.as_ref().is_some_and(|s| s.chars().count() > 255)
            || !ids.insert(item.menu_id)
        {
            invalid!(items => "Jumlah atau menu tidak valid.");
        }
        let menu = Menu::find_or_fail(item.menu_id).await?;
        if menu.deleted_at.is_some() {
            invalid!(items => "Pilih menu aktif.");
        }
        entries.push((menu, quantity, item.notes.clone()));
    }
    if entries.is_empty() {
        invalid!(items => "Isi setidaknya satu jumlah penjualan.");
    }
    db::transaction(async |_| {
        for (menu, quantity, notes) in entries {
            sales::save_entry(user.id, &menu, form.sold_on, quantity, &notes).await?;
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/sales"))
}
