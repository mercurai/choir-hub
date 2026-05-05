//! choir-hub binary — `choir-hub serve --port 4022`
//!
//! Status: scaffold.

use choir_hub::hub::Hub;

#[tokio::main]
async fn main() {
    let port = std::env::var("CHOIR_HUB_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4022);
    let _hub = Hub::new(port);
    eprintln!("choir-hub scaffold on port {} — implementation pending (#937)", port);
}
