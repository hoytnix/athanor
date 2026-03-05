mod app;
mod config;
mod tui;
mod gemini;
mod patchiest;

use app::App;
use clap::Parser;
use std::error::Error;
use std::env;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(long, default_value = ".")]
    dir: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    
    let mut config = config::load_config();
    if config.gemini_api_key.is_none() {
        config.gemini_api_key = env::var("GOOGLE_API_KEY").ok();
    }
    
    let directory = std::fs::canonicalize(&args.dir)?
        .to_string_lossy()
        .into_owned();

    env::set_current_dir(&args.dir)?;

    let app = App::new(directory, config);

    tui::run_app(app)?;

    Ok(())
}
