use crate::models::Category;
use crate::services::csv_import::category_hash;
use laravel::model::{FoundOrCreated, create};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryInput {
    name: String,
}

pub async fn index() -> laravel::Result<View> {
    let categories = Category::query().order_by(Category::name).get().await?;
    Ok(view("categories", data! { categories }))
}

pub async fn store(form: Valid<CategoryInput>) -> laravel::Result<Redirect> {
    let name = form.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > 100 {
        invalid!(name => "Nama kategori wajib diisi dan maksimal 100 karakter.");
    }
    let hash = category_hash(&name);
    let result = Category::first_or_create(
        Category::normalized_hash.eq(&hash),
        create!(Category {
            name: &name,
            normalized_hash: &hash
        }),
    )
    .found_or_created()
    .await?;
    match result {
        FoundOrCreated::Found(_) | FoundOrCreated::Created(_) => {}
    }
    Ok(Redirect::to("/categories"))
}
