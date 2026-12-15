use crate::models::{Ingredient, MenuIngredient};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

#[laravel::input]
#[validate(authenticated)]
pub struct IngredientInput {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, max_length(50))]
    kind: String,
    #[validate(required, max_length(30))]
    unit: String,
    #[validate(required, min_value(0), max_value(9999999999.99))]
    unit_price: Decimal,
    #[validate(max_length(150))]
    supplier: Option<String>,
}

#[laravel::query]
pub struct IngredientFilters {
    search: Option<String>,
    kind: Option<String>,
    per_page: Option<u64>,
}

pub async fn index(Query(filters): Query<IngredientFilters>) -> laravel::Result<View> {
    let all = Ingredient::query().order_by(Ingredient::kind).get().await?;
    let mut kinds: Vec<String> = all.into_iter().map(|i| i.kind).collect();
    kinds.dedup();
    let search = filters.search.unwrap_or_default().trim().to_owned();
    let kind = filters.kind.unwrap_or_default().trim().to_owned();
    let per_page = filters
        .per_page
        .filter(|n| [3, 5, 7, 10, 20, 50].contains(n))
        .unwrap_or(7);
    let mut query = Ingredient::query();
    if !search.is_empty() {
        query = query.filter(Ingredient::name.contains(&search) | Ingredient::supplier.contains(&search));
    }
    if !kind.is_empty() {
        query = query.filter(Ingredient::kind.eq(&kind));
    }
    let ingredients = query
        .order_by(Ingredient::name)
        .order_by(Ingredient::id)
        .paginate(per_page)
        .await?
        .with_query_string();
    Ok(view(
        "ingredients",
        data! { ingredients, kinds, search, kind, per_page },
    ))
}

pub async fn store(form: Valid<IngredientInput>) -> laravel::Result<Redirect> {
    create!(Ingredient {
        name: &form.name,
        kind: &form.kind,
        unit: &form.unit,
        unit_price: &form.unit_price,
        supplier: &form.supplier
    })
    .await?;
    Ok(Redirect::to("/ingredients"))
}

pub async fn edit(ingredient: Ingredient) -> View {
    view("ingredient-edit", data! { ingredient })
}

pub async fn update(mut ingredient: Ingredient, form: Valid<IngredientInput>) -> laravel::Result<Redirect> {
    update!(ingredient {
        name: &form.name,
        kind: &form.kind,
        unit: &form.unit,
        unit_price: &form.unit_price,
        supplier: &form.supplier
    })
    .await?;
    Ok(Redirect::to("/ingredients"))
}

pub async fn destroy(ingredient: Ingredient) -> laravel::Result<Redirect> {
    if MenuIngredient::query()
        .filter(MenuIngredient::ingredient_id.eq(ingredient.id))
        .exists()
        .await?
    {
        invalid!(ingredient => "Bahan masih digunakan dalam komposisi menu.");
    }
    ingredient.delete().await?;
    Ok(Redirect::to("/ingredients"))
}
