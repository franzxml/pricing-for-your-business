use crate::models::{Menu, Promotion};
use crate::services::pricing;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;
use serde::Serialize;

#[laravel::input]
#[validate(authenticated)]
pub struct PromotionInput {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required, exists(Menu::id))]
    menu_id: u64,
    #[validate(required, one_of("persentase", "nominal_tetap"))]
    discount_type: String,
    #[validate(required, min_value(0), max_value(9999999999.99))]
    discount: Decimal,
    #[validate(min_value(0))]
    target_margin: Option<Decimal>,
}
#[laravel::query]
pub struct Filters {
    q: Option<String>,
    per_page: Option<u64>,
}
#[derive(Serialize)]
struct MenuOption {
    id: u64,
    name: String,
    price: Decimal,
    cost: Option<Decimal>,
    target: Decimal,
}
#[derive(Serialize)]
struct Row {
    id: u64,
    name: String,
    menu: String,
    normal: Decimal,
    price: Decimal,
    cost: Decimal,
    margin: Decimal,
    target: Decimal,
    below_cost: bool,
    below_target: bool,
}

async fn options() -> laravel::Result<Vec<MenuOption>> {
    let menus = Menu::query()
        .filter(Menu::deleted_at.is_null())
        .order_by(Menu::name)
        .get()
        .await?;
    let mut options = Vec::new();
    for menu in menus {
        let cost = pricing::details(&menu).await?.1;
        options.push(MenuOption {
            id: menu.id,
            name: menu.name,
            price: menu.selling_price,
            cost,
            target: menu.target_margin,
        });
    }
    Ok(options)
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<View> {
    let q = filters.q.unwrap_or_default().trim().to_owned();
    let per_page = filters
        .per_page
        .filter(|n| [3, 5, 7, 10, 20, 50].contains(n))
        .unwrap_or(5);
    let mut query = Promotion::query();
    if !q.is_empty() {
        query = query.filter(Promotion::name.contains(&q));
    }
    let promotions = query
        .order_by(Promotion::id.desc())
        .paginate(per_page)
        .await?
        .with_query_string();
    let mut rows = Vec::new();
    for promo in promotions.items() {
        let menu = Menu::find_or_fail(promo.menu_id).await?;
        rows.push(Row {
            id: promo.id,
            name: promo.name.clone(),
            menu: menu.name,
            normal: promo.normal_price.clone(),
            price: promo.promo_price.clone(),
            cost: promo.cost_snapshot.clone(),
            margin: promo.margin.clone(),
            target: promo.target_margin.clone(),
            below_cost: promo.promo_price < promo.cost_snapshot,
            below_target: promo.margin < promo.target_margin,
        });
    }
    Ok(view("promotions", data! { promotions, rows, q, per_page }))
}

pub async fn create_form() -> laravel::Result<View> {
    let options = options().await?;
    Ok(view(
        "promotion-form",
        data! { options, promotion => Option::<Promotion>::None },
    ))
}
pub async fn edit(promotion: Promotion) -> laravel::Result<View> {
    let options = options().await?;
    Ok(view("promotion-form", data! { options, promotion => Some(promotion) }))
}

async fn save(promotion: Option<Promotion>, form: &PromotionInput) -> laravel::Result<Promotion> {
    let menu = Menu::find_or_fail(form.menu_id).await?;
    if menu.deleted_at.is_some() {
        return Err(laravel::abort(404).into());
    }
    let target = form.target_margin.clone().unwrap_or_else(|| menu.target_margin.clone());
    if target >= Decimal::from(100) {
        invalid!(target_margin => "Target margin harus kurang dari 100%.");
    }
    if form.discount_type == "persentase" && form.discount > Decimal::from(100) {
        invalid!(discount => "Diskon persentase maksimal 100%.");
    }
    if form.discount_type == "nominal_tetap" && form.discount > menu.selling_price {
        invalid!(discount => "Diskon melebihi harga jual.");
    }
    let cost = pricing::details(&menu)
        .await?
        .1
        .unwrap_or_else(|| Decimal::from(0))
        .round(2);
    let normal = menu.selling_price.round(2);
    let reduction = if form.discount_type == "persentase" {
        (&normal * &form.discount / Decimal::from(100)).round(2)
    } else {
        form.discount.round(2)
    };
    let price = (&normal - &reduction).round(2);
    let profit = (&price - &cost).round(2);
    let margin = if price > Decimal::from(0) {
        ((&profit / &price) * Decimal::from(100)).round(2)
    } else if cost > Decimal::from(0) {
        Decimal::from(-100)
    } else {
        Decimal::from(0)
    };
    if let Some(mut promo) = promotion {
        update!(promo {
            menu_id: menu.id,
            name: &form.name,
            discount_type: &form.discount_type,
            discount: &form.discount,
            target_margin: &target,
            normal_price: &normal,
            cost_snapshot: &cost,
            discount_amount: &reduction,
            promo_price: &price,
            profit: &profit,
            margin: &margin
        })
        .await?;
        Ok(promo)
    } else {
        create!(Promotion {
            menu_id: menu.id,
            name: &form.name,
            discount_type: &form.discount_type,
            discount: &form.discount,
            target_margin: &target,
            normal_price: &normal,
            cost_snapshot: &cost,
            discount_amount: &reduction,
            promo_price: &price,
            profit: &profit,
            margin: &margin
        })
        .await
    }
}

pub async fn store(form: Valid<PromotionInput>) -> laravel::Result<Redirect> {
    save(None, &form).await?;
    Ok(Redirect::to("/promotions"))
}
pub async fn update(promotion: Promotion, form: Valid<PromotionInput>) -> laravel::Result<Redirect> {
    save(Some(promotion), &form).await?;
    Ok(Redirect::to("/promotions"))
}
pub async fn destroy(promotion: Promotion) -> laravel::Result<Redirect> {
    promotion.delete().await?;
    Ok(Redirect::to("/promotions"))
}
