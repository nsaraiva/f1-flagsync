mod app;
mod ble;
mod menu;
mod protocol;
mod livef1;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // app::run().await
    livef1::negotiate_live_timing_session().await;
    Ok(())
}

