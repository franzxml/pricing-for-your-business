use crate::models::{Menu, Sale, SaleChange};
use crate::services::pricing;
use laravel::model::{FoundOrCreated, create, update};
use laravel::time::civil::Date;

/// The caller wraps all writes in a transaction.
pub async fn save_entry(
    user_id: u64,
    menu: &Menu,
    sold_on: Date,
    quantity: u32,
    notes: &Option<String>,
) -> laravel::Result<()> {
    let cost = pricing::details(menu).await?.1;
    let result = Sale::first_or_create(
        Sale::menu_id.eq(menu.id) & Sale::sold_on.eq(sold_on),
        create!(Sale {
            menu_id: menu.id,
            user_id,
            sold_on,
            quantity,
            notes,
            recorded_price: &menu.selling_price,
            recorded_cost: &cost
        }),
    )
    .found_or_created()
    .await?;
    if let FoundOrCreated::Found(mut sale) = result {
        let old_quantity = sale.quantity;
        update!(sale { quantity, notes }).await?;
        if old_quantity != quantity {
            create!(SaleChange {
                sale_id: sale.id,
                user_id,
                old_quantity,
                new_quantity: quantity
            })
            .await?;
        }
    }
    Ok(())
}
