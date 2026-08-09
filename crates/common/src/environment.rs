use anyhow::Result;
use dotenv::dotenv;
use log::LevelFilter;
use std::env;

pub struct Env {
    pub log_level: LevelFilter,
}

impl Env {
    pub fn load(debug: bool) -> Result<Self> {
        // Check file exists or give detailed error message
        dotenv().ok();
        // Load env
        
        let log_level = if !debug {
            Self::load_level_filter()
        } else {
            LevelFilter::Debug
        };

        Ok(Env { log_level })
    }
    pub fn with_command_args(self, _args: String) -> Self {
        todo!()
    }

    fn load_level_filter() -> LevelFilter {
        let env_level: String = env::var("LOG_LEVEL")
            .unwrap_or("INFO".to_string())
            .to_ascii_uppercase();
        match env_level.as_str() {
            "DEBUG" => LevelFilter::Debug,
            "INFO" => LevelFilter::Info,
            "WARM" => LevelFilter::Warn,
            "ERROR" => LevelFilter::Error,
            _ => LevelFilter::Info,
        }
    }
}
