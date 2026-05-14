use atsm_help::{config::Config, presentation, telemetry};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init();

    let config = Config::from_env()?;
    tracing::info!(env = %config.app_env, "atsm-help starting");

    presentation::serve(config).await
}
