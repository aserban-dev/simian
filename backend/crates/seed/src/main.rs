//! `simian-seed seed --fixture | --generate`: loads the committed fixture catalogue or the
//! generated one into the database named by `SIMIAN_DATABASE_URL`.
//! `simian-seed images`: builds the image pools, uploads WebPs to R2 and writes attributed
//! `product_images` rows for the generated catalogue (story 11-3).
//! `simian-seed flags set <key> <json-value>`: sets one kill switch or limit (AD-15).
//! `simian-seed systems unblock <system>`: clears a block (S-5). Prints only counts, keys
//! and error codes (C-9).

use std::process::ExitCode;

use simian_seed::config::Config;

const USAGE: &str = "usage: simian-seed seed --fixture | --generate\n       simian-seed flags set <key> <json-value>\n       simian-seed systems unblock <system>\n       simian-seed images";

enum Command {
    Seed { generate: bool },
    FlagSet(String, serde_json::Value),
    Unblock(String),
    Images,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match args.as_slice() {
        [a, b] if a == "seed" && b == "--fixture" => Command::Seed { generate: false },
        [a, b] if a == "seed" && b == "--generate" => Command::Seed { generate: true },
        [a, b, key, raw] if a == "flags" && b == "set" => {
            match simian_seed::flags::parse(key, raw) {
                Ok(value) => Command::FlagSet(key.clone(), value),
                Err(e) => {
                    eprintln!("simian-seed: error {}", e.code());
                    return ExitCode::from(1);
                }
            }
        }
        [a] if a == "images" => Command::Images,
        [a, b, name] if a == "systems" && b == "unblock" => Command::Unblock(name.clone()),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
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
    // The lazy pool needs a runtime context to be built.
    let _runtime_guard = runtime.enter();
    let pool = match simian_store::connect(&config.database_url, config.db_timeout) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("simian-seed: error {}", e.code());
            return ExitCode::from(1);
        }
    };
    match command {
        Command::Seed { generate } => {
            let result = if generate {
                runtime.block_on(simian_seed::seed_generated(&pool, config.db_timeout))
            } else {
                runtime.block_on(simian_seed::seed_fixture(&pool, config.db_timeout))
            };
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
        Command::Images => {
            let images_config =
                match simian_seed::images::ImagesConfig::from_lookup(|k| std::env::var(k).ok()) {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("simian-seed: {e} ({})", e.code());
                        return ExitCode::from(1);
                    }
                };
            match runtime.block_on(simian_seed::images::run_production(
                &pool,
                config.db_timeout,
                images_config,
            )) {
                Ok(r) => {
                    println!(
                        "simian-seed: pools={} products={} images={} searches={} downloads={} uploads={} skipped_offhost={} skipped_license={}",
                        r.pools,
                        r.products,
                        r.images,
                        r.searches,
                        r.downloads,
                        r.uploads,
                        r.skipped_offhost,
                        r.skipped_license
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("simian-seed: {}", e.message());
                    ExitCode::from(e.exit_code())
                }
            }
        }
        Command::Unblock(name) => {
            match runtime.block_on(simian_seed::systems::unblock(
                &pool,
                config.db_timeout,
                &name,
            )) {
                Ok(true) => {
                    println!("system unblocked {name}");
                    ExitCode::SUCCESS
                }
                Ok(false) => {
                    println!("system not blocked {name}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("simian-seed: {}", e.message());
                    ExitCode::from(e.exit_code())
                }
            }
        }
        Command::FlagSet(key, value) => {
            match runtime.block_on(simian_seed::flags::set(
                &pool,
                config.db_timeout,
                &key,
                &value,
            )) {
                Ok(()) => {
                    println!("simian-seed: flag set {key}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("simian-seed: error {}", e.code());
                    ExitCode::from(1)
                }
            }
        }
    }
}
