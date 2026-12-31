mod browsers;
mod common;
mod connector_visual;
mod interactions;
mod math;
mod operations;
mod parity;
mod regressions;
mod touch;
mod visible;
mod webgl;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let suite = std::env::args().nth(1).unwrap_or_else(|| "all".to_owned());
    let (url, server) = common::serve_dist().await?;
    if suite == "serve" {
        println!("Serving rust/quadro-web/dist at {url}");
        let _ = server.await;
        return Ok(());
    }
    let run_all = suite == "all";
    let result: Result<()> = async {
        if run_all || suite == "operations" {
            operations::run(&url).await?;
        }
        if run_all || suite == "regressions" {
            regressions::run(&url).await?;
        }
        if run_all || suite == "interactions" {
            interactions::run(&url).await?;
        }
        if run_all || suite == "touch" {
            touch::run(&url).await?;
        }
        if run_all || suite == "parity" {
            parity::run(&url).await?;
        }
        if run_all || suite == "visible" {
            visible::run(&url).await?;
        }
        if run_all || suite == "connector-visual" {
            connector_visual::run(&url).await?;
        }
        if run_all || suite == "webgl" {
            webgl::run(&url).await?;
        }
        if run_all || suite == "browsers" {
            browsers::run(&url).await?;
        }
        Ok(())
    }
    .await;
    server.abort();
    result
}
