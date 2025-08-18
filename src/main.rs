
use rmcp::{ServiceExt, transport::io::stdio};
use log::{info};
use once_cell::sync::Lazy;
use std::path::PathBuf;

mod logger;
mod common;

pub static LOG_DIR: Lazy<PathBuf>  = Lazy::new(||{PathBuf::from("./.config")});


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ロギングの初期化
    logger::init_logger("debug", LOG_DIR.join("logs"))?;

    info!("Starting MCP server");

    // Counterサービスを作成し、標準入出力トランスポートで提供
    let service = common::counter::Counter::new().serve(stdio()).await?;

    // クライアントからの要求を待機
    service.waiting().await?;
    Ok(())
}

