use app::models::{Category, Menu, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn menu_can_be_created_archived_and_restored(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Minuman",
        normalized_hash: "test-category"
    })
    .await?;
    let category_id = category.id.to_string();
    app.post("/menu")
        .acting_as(&user)
        .form([
            ("name", "Teh"),
            ("category_id", &category_id),
            ("selling_price", "10000"),
            ("target_margin", "30"),
        ])
        .await
        .assert_redirect_to("/menu");
    let menu = Menu::query().first().await?.expect("menu created");
    app.get("/menu").acting_as(&user).await.assert_ok().assert_see("Teh");
    app.post(&format!("/menu/{}/archive", menu.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/menu");
    assert!(Menu::find_or_fail(menu.id).await?.deleted_at.is_some());
    app.post(&format!("/menu/{}/restore", menu.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/menu");
    assert!(Menu::find_or_fail(menu.id).await?.deleted_at.is_none());
    Ok(())
}

#[laravel::test]
async fn invalid_menu_is_rejected(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Minuman",
        normalized_hash: "test-category"
    })
    .await?;
    let id = category.id.to_string();
    app.post("/menu")
        .acting_as(&user)
        .form([
            ("name", "Teh"),
            ("category_id", &id),
            ("selling_price", "-1"),
            ("target_margin", "100"),
        ])
        .await
        .assert_invalid(&["selling_price"]);
    app.post("/menu")
        .acting_as(&user)
        .form([
            ("name", "Teh"),
            ("category_id", &id),
            ("selling_price", "1"),
            ("target_margin", "100"),
        ])
        .await
        .assert_invalid(&["target_margin"]);
    assert_eq!(Menu::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn updating_price_preserves_history_and_archived_menu_cannot_be_edited(app: Application) -> laravel::Result<()> {
    use app::models::PriceHistory;
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Minuman",
        normalized_hash: "test-category"
    })
    .await?;
    let id = category.id.to_string();
    app.post("/menu")
        .acting_as(&user)
        .form([
            ("name", "Teh"),
            ("category_id", &id),
            ("selling_price", "10000"),
            ("target_margin", "30"),
        ])
        .await
        .assert_redirect_to("/menu");
    let menu = Menu::query().first().await?.expect("menu created");
    let edit_path = format!("/menu/{}/edit", menu.id);
    let update_path = format!("/menu/{}", menu.id);
    app.get(&edit_path).acting_as(&user).await.assert_ok().assert_see("Teh");
    app.post(&update_path)
        .acting_as(&user)
        .form([
            ("name", "Teh Manis"),
            ("category_id", &id),
            ("selling_price", "12000"),
            ("target_margin", "30"),
        ])
        .await
        .assert_redirect_to("/menu");
    let history = PriceHistory::query().first().await?.expect("price history created");
    assert_eq!(history.user_id, user.id);
    assert_eq!(history.old_price, "10000".parse().unwrap());
    assert_eq!(history.new_price, "12000".parse().unwrap());
    app.post(&update_path)
        .acting_as(&user)
        .form([
            ("name", "Teh Manis"),
            ("category_id", &id),
            ("selling_price", "12000"),
            ("target_margin", "40"),
        ])
        .await
        .assert_redirect_to("/menu");
    assert_eq!(PriceHistory::query().count().await?, 1);
    app.post(&format!("/menu/{}/archive", menu.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/menu");
    app.get(&edit_path).acting_as(&user).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn menu_search_and_pagination_keep_their_filters(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Minuman",
        normalized_hash: "test-category"
    })
    .await?;
    let id = category.id.to_string();
    for n in 1..=8 {
        let name = format!("Kopi {n:02}");
        app.post("/menu")
            .acting_as(&user)
            .form([
                ("name", name.as_str()),
                ("category_id", id.as_str()),
                ("selling_price", "1"),
                ("target_margin", "10"),
            ])
            .await
            .assert_redirect_to("/menu");
    }
    let path = format!("/menu?search=Kopi&category_id={id}&per_page=3");
    let first = app.get(&path).acting_as(&user).await;
    first
        .assert_ok()
        .assert_see("Kopi 01")
        .assert_see("Kopi 03")
        .assert_dont_see("Kopi 04");
    let next = format!("{path}&page=2");
    app.get(&next)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Kopi 04")
        .assert_dont_see("Kopi 01");
    Ok(())
}
