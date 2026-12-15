use crate::models::{Ingredient, Menu, MenuIngredient};
use crate::services::pricing;
use laravel::model::{FoundOrCreated, create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

#[laravel::input]
#[validate(authenticated)]
pub struct RecipeInput {
    #[validate(required, exists(Ingredient::id))]
    ingredient_id: u64,
    #[validate(required, min_value(0), max_value(999999999.999))]
    quantity: Decimal,
}

pub async fn index(menu: Menu) -> laravel::Result<View> {
    if menu.deleted_at.is_some() {
        return Err(laravel::abort(404).into());
    }
    let ingredients = Ingredient::query().order_by(Ingredient::name).get().await?;
    let (lines, hpp) = pricing::details(&menu).await?;
    Ok(view("recipe", data! { menu, ingredients, lines, hpp }))
}

pub async fn store(menu: Menu, form: Valid<RecipeInput>) -> laravel::Result<Redirect> {
    if menu.deleted_at.is_some() {
        return Err(laravel::abort(404).into());
    }
    if form.quantity <= Decimal::from(0) {
        invalid!(quantity => "Jumlah harus lebih besar dari nol.");
    }
    let quantity = form.quantity.round(3);
    if quantity <= Decimal::from(0) {
        invalid!(quantity => "Jumlah terlalu kecil setelah pembulatan.");
    }
    let result = MenuIngredient::first_or_create(
        MenuIngredient::menu_id.eq(menu.id) & MenuIngredient::ingredient_id.eq(form.ingredient_id),
        create!(MenuIngredient {
            menu_id: menu.id,
            ingredient_id: form.ingredient_id,
            quantity
        }),
    )
    .found_or_created()
    .await?;
    if matches!(result, FoundOrCreated::Found(_)) {
        invalid!(ingredient_id => "Bahan sudah ada dalam komposisi.");
    }
    Ok(Redirect::to(format!("/menu/{}/ingredients", menu.id)))
}

pub async fn destroy(menu: Menu, menu_ingredient: MenuIngredient) -> laravel::Result<Redirect> {
    if menu.deleted_at.is_some() || menu_ingredient.menu_id != menu.id {
        return Err(laravel::abort(404).into());
    }
    menu_ingredient.delete().await?;
    Ok(Redirect::to(format!("/menu/{}/ingredients", menu.id)))
}

#[laravel::input]
#[validate(authenticated)]
pub struct QuantityInput {
    #[validate(required, min_value(0), max_value(999999999.999))]
    quantity: Decimal,
}

pub async fn update(
    menu: Menu,
    mut menu_ingredient: MenuIngredient,
    form: Valid<QuantityInput>,
) -> laravel::Result<Redirect> {
    if menu.deleted_at.is_some() || menu_ingredient.menu_id != menu.id {
        return Err(laravel::abort(404).into());
    }
    let quantity = form.quantity.round(3);
    if quantity <= Decimal::from(0) {
        invalid!(quantity => "Jumlah harus lebih besar dari nol setelah pembulatan.");
    }
    update!(menu_ingredient { quantity }).await?;
    Ok(Redirect::to(format!("/menu/{}/ingredients", menu.id)))
}
