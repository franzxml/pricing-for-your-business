use app::models::{Category, Ingredient, Menu, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn menu_csv_import_handles_duplicates_invalid_rows_and_bom(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let csv = "\u{feff}nama_menu;kategori_menu;harga_jual;target_margin\nNasi;Makanan;12.000;30\nnasi;Makanan;100;30\nRusak;Makanan;abc;30\n";
    let response = app
        .post("/menu/import")
        .acting_as(&user)
        .attach("file", Attachment::from_data(csv.as_bytes().to_vec(), "menu.csv"))
        .await;
    response.assert_redirect_to("/menu");
    assert_eq!(Menu::query().count().await?, 1);
    assert_eq!(Category::query().count().await?, 1);
    app.get("/menu")
        .acting_as(&user)
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see("1 menu ditambahkan, 1 duplikat, 1 baris gagal");
    Ok(())
}

#[laravel::test]
async fn ingredient_csv_import_rejects_excess_and_invalid_files(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;
    let csv = "nama_bahan,jenis,satuan,harga_satuan,nama_supplier\nTepung,Bahan,kg,12000,Pasar\nTepung,Bahan,kg,12000,Pasar\n";
    app.post("/ingredients/import")
        .acting_as(&user)
        .attach("file", Attachment::from_data(csv.as_bytes().to_vec(), "bahan.csv"))
        .await
        .assert_redirect_to("/ingredients");
    assert_eq!(Ingredient::query().count().await?, 1);
    let large = format!(
        "nama_bahan,jenis,satuan,harga_satuan,nama_supplier\n{}",
        "X,Bahan,kg,1,Pasar\n".repeat(1001)
    );
    app.post("/ingredients/import")
        .acting_as(&user)
        .attach("file", Attachment::from_data(large.into_bytes(), "bahan.csv"))
        .await
        .assert_invalid(&["file"]);
    app.post("/ingredients/import")
        .acting_as(&user)
        .attach("file", Attachment::fake("bahan.csv", 2049))
        .await
        .assert_invalid(&["file"]);
    assert_eq!(Ingredient::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn sales_csv_import_uses_transaction_prices_and_skips_existing_dates(app: Application) -> laravel::Result<()> {
    use app::models::Sale;
    use laravel::numeric::Decimal;
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    let menu = create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: "20000".parse::<Decimal>().unwrap(),
        target_margin: "30".parse::<Decimal>().unwrap(),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    let id = menu.id.to_string();
    app.post("/sales")
        .acting_as(&user)
        .form([("menu_id", id.as_str()), ("sold_on", "2026-12-01"), ("quantity", "1")])
        .await
        .assert_redirect_to("/sales");
    let csv = "tanggal_transaksi,produk,harga_item,jumlah\n2026-12-01,Roti,10000,1\n2026-12-02,Roti,10000,1\n2026-12-02,Roti,16000,3\n2026-12-03,Tidak ada,1,1\n";
    let response = app
        .post("/sales/import")
        .acting_as(&user)
        .attach("file", Attachment::from_data(csv.as_bytes().to_vec(), "sales.csv"))
        .await;
    response.assert_redirect_to("/sales");
    let imported = Sale::query().order_by(Sale::sold_on.desc()).first().await?.unwrap();
    assert_eq!(imported.quantity, 4);
    assert_eq!(imported.recorded_price, Some("14500".parse().unwrap()));
    assert_eq!(imported.recorded_cost, None);
    assert_eq!(Sale::query().count().await?, 2);
    app.get("/sales")
        .acting_as(&user)
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see("1 penjualan disimpan, 1 tanggal dilewati, 1 baris gagal");
    Ok(())
}

#[laravel::test]
async fn sales_xlsx_import_checks_structure_and_reads_workbook(app: Application) -> laravel::Result<()> {
    use app::models::Sale;
    use laravel::numeric::Decimal;
    let user = create!(User::factory() { password: "password" }).await?;
    let category = create!(Category {
        name: "Makanan",
        normalized_hash: "food"
    })
    .await?;
    create!(Menu {
        name: "Roti",
        category_id: category.id,
        selling_price: "20000".parse::<Decimal>().unwrap(),
        target_margin: "30".parse::<Decimal>().unwrap(),
        deleted_at: None::<laravel::time::Timestamp>
    })
    .await?;
    app.post("/sales/import")
        .acting_as(&user)
        .attach("file", Attachment::from_data(b"not a workbook".to_vec(), "broken.xlsx"))
        .await
        .assert_invalid(&["file"]);
    app.post("/sales/import")
        .acting_as(&user)
        .attach(
            "file",
            Attachment::from_data(include_bytes!("fixtures/sales.xlsx").to_vec(), "sales.xlsx"),
        )
        .await
        .assert_redirect_to("/sales");
    let imported = Sale::query().first().await?.unwrap();
    assert_eq!(imported.quantity, 2);
    assert_eq!(imported.recorded_price, Some("15000".parse().unwrap()));
    Ok(())
}
