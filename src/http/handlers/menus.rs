use crate::models::{Category, Menu, PriceHistory, User};
use laravel::auth::Authenticated;
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

#[laravel::input]
#[validate(authenticated)]
pub struct MenuInput {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, exists(Category::id))]
    category_id: u64,
    #[validate(required, min_value(0), max_value(9999999999.99))]
    selling_price: Decimal,
    #[validate(required, min_value(0))]
    target_margin: Decimal,
}

#[laravel::query]
pub struct MenuFilters {
    search: Option<String>,
    category_id: Option<u64>,
    tab: Option<String>,
    per_page: Option<u64>,
}

pub async fn index(Query(filters): Query<MenuFilters>) -> laravel::Result<View> {
    let categories = Category::query().order_by(Category::name).get().await?;
    let archived = filters.tab.as_deref() == Some("deleted");
    let per_page = filters
        .per_page
        .filter(|n| [3, 5, 7, 10, 20, 50].contains(n))
        .unwrap_or(7);
    let search = filters.search.unwrap_or_default().trim().to_owned();
    let mut query = Menu::query();
    query = if archived {
        query.filter(!Menu::deleted_at.is_null())
    } else {
        query.filter(Menu::deleted_at.is_null())
    };
    if !search.is_empty() {
        query = query.filter(Menu::name.contains(&search));
    }
    if let Some(id) = filters.category_id {
        query = query.filter(Menu::category_id.eq(id));
    }
    let menus = query
        .order_by(Menu::name)
        .order_by(Menu::id)
        .paginate(per_page)
        .await?
        .with_query_string();
    let selected_category = filters.category_id;
    Ok(view(
        "menus",
        data! { categories, menus, archived, per_page, search, selected_category },
    ))
}

pub async fn store(form: Valid<MenuInput>) -> laravel::Result<Redirect> {
    if form.target_margin >= Decimal::from(100) {
        invalid!(target_margin => "Target margin harus kurang dari 100%.");
    }
    create!(Menu {
        name: &form.name,
        category_id: form.category_id,
        selling_price: &form.selling_price,
        target_margin: &form.target_margin,
        deleted_at: None::<laravel::time::Timestamp>,
    })
    .await?;
    Ok(Redirect::to("/menu"))
}

pub async fn archive(mut menu: Menu) -> laravel::Result<Redirect> {
    if menu.deleted_at.is_none() {
        update!(menu {
            deleted_at: laravel::now()
        })
        .await?;
    }
    Ok(Redirect::to("/menu"))
}

pub async fn restore(mut menu: Menu) -> laravel::Result<Redirect> {
    if menu.deleted_at.is_some() {
        update!(menu {
            deleted_at: None::<laravel::time::Timestamp>
        })
        .await?;
    }
    Ok(Redirect::to("/menu"))
}

pub async fn edit(menu: Menu) -> laravel::Result<View> {
    if menu.deleted_at.is_some() {
        return Err(laravel::abort(404).into());
    }
    let categories = Category::query().order_by(Category::name).get().await?;
    Ok(view("menu-edit", data! { menu, categories }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut menu: Menu,
    form: Valid<MenuInput>,
) -> laravel::Result<Redirect> {
    if menu.deleted_at.is_some() {
        return Err(laravel::abort(404).into());
    }
    if form.target_margin >= Decimal::from(100) {
        invalid!(target_margin => "Target margin harus kurang dari 100%.");
    }
    let old_price = menu.selling_price.clone();
    let new_price = form.selling_price.clone();
    db::transaction(async |_| {
        update!(menu {
            name: &form.name,
            category_id: form.category_id,
            selling_price: &new_price,
            target_margin: &form.target_margin
        })
        .await?;
        if (&new_price - &old_price).abs() >= "0.01".parse::<Decimal>().expect("constant decimal") {
            create!(PriceHistory {
                menu_id: menu.id,
                user_id: user.id,
                old_price: old_price.round(2),
                new_price: new_price.round(2),
                source: "manual",
                changed_at: laravel::now()
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/menu"))
}
