mod actions;
mod cli;
mod domain;
mod handlers;
mod infra;
mod responders;
mod services;
mod types;
mod utils;

use self::cli::*;

fn usage() {
    println!("Usage: treemap command");
    println!();
    println!("Commands:");
    println!("  backup-database         -- create a database backup");
    println!("  dispatch-emails         -- run the email dispatcher daemon");
    println!("  dispatch-panoramas      -- process draft panoramas");
    println!("  dispatch-queue          -- run the queue consumer daemon");
    println!("  export-database         -- create an anonymized data export");
    println!("  merge-replaced-trees [N] -- link duplicate trees as replaced");
    println!("  migrate-timestamps      -- backfill update timestamps");
    println!("  migrate-tree-props      -- import trees_props into the change journal");
    println!("  osm-pull                -- get new trees from OpenStreetMap");
    println!("  osm-push                -- send new trees to OSM");
    println!("  osm-push-changes        -- send tree updates to OSM");
    println!("  osm-push-delete         -- remove deleted trees from OSM");
    println!("  osm-remap-duplicates    -- fix OSM IDs for merged trees");
    println!("  refresh-panorama-stats  -- recompute panorama geometry and bounds");
    println!("  scan-panoramas          -- scan and calculate file sizes for panoramas");
    println!("  serve                   -- run the web server");
    println!("  storage-sync            -- snapshot object storage inventory");
    println!("  update-tree-address N   -- update street address for a single tree");
    println!("  update-tree-addresses   -- update street address for all trees");
    println!("  upload-files            -- move local files to S3");
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Read environment overrides from the .env file.
    dotenv::dotenv().ok();

    let command_arg = std::env::args().nth(1);

    let _sentry_guard = crate::utils::sentry::init();

    let command = match command_arg {
        Some(value) => value,

        None => {
            println!("Command not specified.");
            usage();
            return Ok(());
        }
    };

    sentry::configure_scope(|scope| {
        scope.set_tag("command", command.clone());
    });

    if let Err(error) = run(&command).await {
        log::error!("Command {command} failed: {error}");
        crate::utils::sentry::flush();
        std::process::exit(1);
    }

    Ok(())
}

async fn run(command: &str) -> crate::types::Result<()> {
    match command {
        "serve" => serve_command().await,
        "storage-sync" => storage_sync_command().await,
        "backup-database" => backup_database_command().await,
        "dispatch-emails" => dispatch_emails_command().await,
        "dispatch-panoramas" => dispatch_panoramas_command().await,
        "scan-panoramas" => scan_panoramas_command().await,
        "refresh-panorama-stats" => refresh_panorama_stats_command().await,
        "merge-replaced-trees" => merge_replaced_trees_command().await,
        "migrate-timestamps" => migrate_timestamps_command().await,
        "migrate-tree-props" => migrate_tree_props_command().await,

        "osm-pull" => osm_pull_command().await,
        "osm-push" => osm_push_command().await,
        "osm-push-changes" => osm_push_changes_command().await,
        "osm-push-delete" => osm_push_delete_command().await,
        "osm-remap-duplicates" => osm_remap_duplicates_command().await,

        "update-tree-address" => update_tree_address_command().await,
        "update-tree-addresses" => update_tree_addresses_command().await,
        "upload-files" => upload_files_command().await,
        "dispatch-queue" => dispatch_queue_command().await,
        "export-database" => export_database_command().await,

        _ => {
            println!("Command {command} not understood.");
            Ok(())
        }
    }
}
