use std::collections::BTreeMap;

use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/version", version);
}

async fn version() -> Json<BTreeMap<&'static str, &'static str>> {
    Json(BTreeMap::from([
        ("name", "super-fitness"),
        ("version", env!("CARGO_PKG_VERSION")),
    ]))
}
