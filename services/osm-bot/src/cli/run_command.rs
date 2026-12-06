//! The `run` command: bootstrap, then the pull and push loop.

use crate::domain::now_timestamp;
use crate::domain::CursorRepository;
use crate::domain::MappingRepository;
use crate::domain::MirrorRepository;
use crate::domain::PendingRepository;
use crate::infra::api::AppClient;
use crate::infra::database::BotDatabase;
use crate::infra::database::META_LAST_SUCCESS_AT;
use crate::infra::osm::OsmClient;
use crate::infra::osm::OSM_API_URL;
use crate::infra::overpass::OverpassClient;
use crate::infra::secrets::get_changeset_size;
use crate::infra::secrets::get_database;
use crate::infra::secrets::get_min_age;
use crate::infra::secrets::get_poll_interval;
use crate::infra::secrets::get_pull_source;
use crate::infra::secrets::get_secret;
use crate::infra::secrets::require_secret;
use crate::infra::secrets::Secret;
use crate::services::BootstrapService;
use crate::services::PullConfig;
use crate::services::PullService;
use crate::services::PushConfig;
use crate::services::PushService;
use crate::services::PushState;
use anyhow::bail;
use anyhow::Context;
use log::error;
use log::info;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default)]
pub struct RunOptions {
    pub once: bool,
    pub pull_only: bool,
    pub push_only: bool,
    pub dry_run: bool,
}

pub async fn run_command(options: RunOptions) -> anyhow::Result<()> {
    if options.pull_only && options.push_only {
        bail!("--pull-only and --push-only are mutually exclusive");
    }

    let api_url = require_secret(Secret::ApiUrl)?;
    let source = get_pull_source()?;
    let overpass_endpoint = require_secret(Secret::OverpassEndpoint)?;
    let changeset_size = get_changeset_size()?;
    let min_age = get_min_age()?;
    let poll_interval = get_poll_interval()?;
    let database = get_database();
    let contact = require_secret(Secret::Contact)?;
    let hashtag = get_secret(Secret::Hashtag);
    let activity = get_secret(Secret::Activity);
    let osm_token = require_secret(Secret::OsmToken)?;
    let app_api_key = require_secret(Secret::AppApiKey)?;

    let db = BotDatabase::open(&database).await?;

    let api = AppClient::new(&api_url, &app_api_key);
    let osm = OsmClient::new(OSM_API_URL, &osm_token, hashtag, activity, &contact);
    let overpass = OverpassClient::new(&overpass_endpoint, &contact);

    let bootstrap = BootstrapService::new(
        api.clone(),
        MappingRepository::new(&db),
        CursorRepository::new(&db),
        db.clone(),
    );

    bootstrap.run().await.context("Bootstrap failed")?;

    let me = api
        .get_me()
        .await
        .context("Cannot resolve the service user")?;
    let service_user_id = me.user.numeric_id()?;

    info!("Acting as the service user {service_user_id}.");

    let pull = PullService::new(
        api.clone(),
        overpass,
        MirrorRepository::new(&db),
        MappingRepository::new(&db),
        PullConfig { source },
    );
    let push = PushService::new(
        api,
        osm,
        PushState {
            mirror: MirrorRepository::new(&db),
            mapping: MappingRepository::new(&db),
            pending: PendingRepository::new(&db),
            cursor: CursorRepository::new(&db),
            db: db.clone(),
        },
        PushConfig {
            changeset_size,
            min_age,
            dry_run: options.dry_run,
        },
        service_user_id,
    );

    info!(
        "Starting the OSM sync loop (poll every {}s{}).",
        poll_interval,
        if options.once { ", single cycle" } else { "" }
    );

    loop {
        match run_cycle(&options, &pull, &push, &db).await {
            Ok(()) => {
                if options.once {
                    return Ok(());
                }
            }
            Err(error) => {
                if options.once {
                    return Err(error);
                }

                error!("Sync cycle failed: {error:#}");
            }
        }

        tokio::time::sleep(Duration::from_secs(poll_interval)).await;
    }
}

async fn run_cycle(
    options: &RunOptions,
    pull: &PullService,
    push: &PushService,
    db: &BotDatabase,
) -> anyhow::Result<()> {
    if !options.push_only {
        pull.run(options.dry_run).await?;
    }

    if !options.pull_only {
        push.run().await?;
    }

    db.set_meta(META_LAST_SUCCESS_AT, now_timestamp()).await?;

    info!("Sync cycle finished.");

    Ok(())
}
