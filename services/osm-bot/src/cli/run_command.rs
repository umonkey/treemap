//! The `run` command: bootstrap, then the pull and push loop.

use crate::domain::now_timestamp;
use crate::domain::CursorRepository;
use crate::domain::MappingRepository;
use crate::domain::MirrorRepository;
use crate::domain::PendingRepository;
use crate::infra::api::AppClient;
use crate::infra::config::Config;
use crate::infra::database::BotDatabase;
use crate::infra::database::META_LAST_SUCCESS_AT;
use crate::infra::osm::OsmClient;
use crate::infra::osm::OSM_API_URL;
use crate::infra::overpass::OverpassClient;
use crate::infra::secrets::Secrets;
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

    let config = Config::load().context("Cannot load the configuration")?;
    let secrets = Secrets::load(&config.secrets_path).context("Cannot load the secrets")?;
    let db = BotDatabase::open(&config.database).await?;

    let api = AppClient::new(&config.api_url, &secrets.app_api_key);
    let osm = OsmClient::new(
        OSM_API_URL,
        &secrets.osm_token,
        config.hashtag.clone(),
        config.activity.clone(),
        &config.contact,
    );
    let overpass = OverpassClient::new(&config.overpass_endpoint, &config.contact);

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
        PullConfig { bbox: config.bbox },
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
            changeset_size: config.changeset_size,
            min_age: config.min_age,
            dry_run: options.dry_run,
        },
        service_user_id,
    );

    info!(
        "Starting the OSM sync loop (poll every {}s{}).",
        config.poll_interval,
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

        tokio::time::sleep(Duration::from_secs(config.poll_interval)).await;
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
