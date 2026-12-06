//! `simian-seed seed --fixture`: loads the committed fixture catalogue into the database
//! named by `SIMIAN_DATABASE_URL`. Prints only counts and error codes (C-9).

use std::process::ExitCode;

use simian_seed::config::Config;

const USAGE: &str = "usage: simian-seed seed --fixture";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args != ["seed", "--fixture"] {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("simian-seed: {e} ({})", e.code());
            return ExitCode::from(1);
        }
    };
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(_) => {
            eprintln!("simian-seed: error runtime_unavailable");
            return ExitCode::from(1);
        }
    };
    let result = runtime.block_on(async {
        let pool = simian_store::connect(&config.database_url, config.db_timeout)?;
        simian_seed::seed_fixture(&pool, config.db_timeout).await
    });
    match result {
        Ok(c) => {
            println!(
                "simian-seed: categories={} products={} images={}",
                c.categories, c.products, c.images
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("simian-seed: error {}", e.code());
            ExitCode::from(1)
        }
    }
}
