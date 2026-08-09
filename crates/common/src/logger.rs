use anyhow::Result;
use env_logger::{Builder, Env};
use log::LevelFilter;

/// Initialize stdout logger
/// TODO: Add specific Syslogger
/// TODO: Add own file logger
/// TODO: Add collector logger -> output to database zabbix or prometheus
pub fn initialize_logger(log_level: &LevelFilter) -> Result<()> {
    let env = Env::default();

    Builder::from_env(env)
        .filter_level(log_level.clone())
        .format_level(false)
        .format_timestamp_millis()
        .init();

    Ok(())
}
