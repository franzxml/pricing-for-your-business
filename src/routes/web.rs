use crate::http::handlers::{
    auth, bundles, categories, criteria, dashboard, imports, ingredients, market, menus, performance, pricing,
    promotions, recipes, recommendations, sales, saw,
};
use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/dashboard"));
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show);
        route.post("/login", auth::login);
    });
    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.get("/dashboard/export", dashboard::export);
        route.get("/ingredients", ingredients::index);
        route.post("/ingredients", ingredients::store);
        route.get("/ingredients/{ingredient}/edit", ingredients::edit);
        route.post("/ingredients/{ingredient}", ingredients::update);
        route.post("/ingredients/{ingredient}/delete", ingredients::destroy);
        route.get("/promotions", promotions::index);
        route.get("/promotions/create", promotions::create_form);
        route.post("/promotions", promotions::store);
        route.get("/promotions/{promotion}/edit", promotions::edit);
        route.post("/promotions/{promotion}", promotions::update);
        route.post("/promotions/{promotion}/delete", promotions::destroy);
        route.get("/bundles", bundles::index);
        route.get("/bundles/create", bundles::create_form);
        route.post("/bundles", bundles::store);
        route.get("/bundles/{bundle}/edit", bundles::edit);
        route.post("/bundles/{bundle}", bundles::update);
        route.post("/bundles/{bundle}/delete", bundles::destroy);
        route.get("/recommendations", recommendations::index);
        route.post("/recommendations/{saw_result}/save", recommendations::save);
        route.post("/recommendations/{saw_result}/apply", recommendations::apply);
        route.get("/saw", saw::index);
        route.post("/saw", saw::run);
        route.get("/saw/{saw_run}", saw::show);
        route.get("/criteria", criteria::index);
        route.post("/criteria", criteria::store);
        route.post("/criteria/{criterion}", criteria::update);
        route.post("/criteria/{criterion}/delete", criteria::destroy);
        route.get("/performance", performance::index);
        route.post("/sales/import", imports::sales);
        route.post("/sales/batch", sales::batch);
        route.get("/sales", sales::index);
        route.post("/sales", sales::store);
        route.get("/sales/{sale}/edit", sales::edit);
        route.post("/sales/{sale}", sales::update);
        route.post("/sales/{sale}/delete", sales::destroy);
        route.get("/market", market::index);
        route.post("/market", market::store);
        route.get("/market/{market_price}/edit", market::edit);
        route.post("/market/{market_price}", market::update);
        route.post("/market/{market_price}/delete", market::destroy);
        route.get("/pricing", pricing::index);
        route.post("/menu/import", imports::menus);
        route.post("/ingredients/import", imports::ingredients);
        route.get("/menu/sample.csv", imports::menu_sample);
        route.get("/ingredients/sample.csv", imports::ingredient_sample);
        route.get("/menu", menus::index);
        route.post("/menu", menus::store);
        route.get("/menu/{menu}/ingredients", recipes::index);
        route.post("/menu/{menu}/ingredients", recipes::store);
        route.post("/menu/{menu}/ingredients/{menu_ingredient}", recipes::update);
        route.post("/menu/{menu}/ingredients/{menu_ingredient}/delete", recipes::destroy);
        route.get("/menu/{menu}/edit", menus::edit);
        route.post("/menu/{menu}", menus::update);
        route.post("/menu/{menu}/archive", menus::archive);
        route.post("/menu/{menu}/restore", menus::restore);
        route.get("/categories", categories::index);
        route.post("/categories", categories::store);
        route.post("/logout", auth::logout);
    });
    route.fallback(async || laravel::abort(404));
}
