use crate::domain::api_token::ApiTokenService;
use crate::domain::email::{EmailRepository, EmailService};
use crate::domain::instance::InstanceService;
use crate::domain::journal::Source;
use crate::domain::user::UserService;
use crate::infra::batch::BatchClient;
use crate::infra::database::Database;
use crate::infra::queue::Queue;
use crate::infra::secrets::{get_secret_or, require_secret, EnvVar};
use crate::infra::storage::{
    create_driver, BackupBucket, FileBucket, PanoramaBucket, PanoramaSourceBucket,
};
use crate::infra::tokens::TokenService;
use crate::types::*;
use crate::utils::get_request_domain;
use actix_web::HttpRequest;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::Instant;

pub type BboxCache = Arc<RwLock<HashMap<u64, (Instant, Option<[f64; 4]>)>>>;

pub trait Context {
    fn database(&self) -> Arc<Database>;
    fn source(&self) -> Source;
    fn queue(&self) -> Arc<Queue>;
    fn tokens(&self) -> Arc<TokenService>;
    fn storage(&self) -> Arc<FileBucket>;
    #[allow(dead_code)]
    fn backups(&self) -> Arc<BackupBucket>;
    #[allow(dead_code)]
    fn panoramas_source(&self) -> Arc<PanoramaSourceBucket>;
    #[allow(dead_code)]
    fn panoramas(&self) -> Arc<PanoramaBucket>;
    fn batch(&self) -> Arc<BatchClient>;
    #[allow(dead_code)]
    fn email(&self) -> Arc<EmailService>;
    fn bbox_cache(&self) -> BboxCache;
}

pub trait Injectable {
    fn inject(ctx: &dyn Context) -> Result<Self>
    where
        Self: Sized;
}

impl dyn Context + '_ {
    pub fn build<T: Injectable>(&self) -> Result<T> {
        T::inject(self)
    }
}

pub trait ContextExt: Context {
    fn build<T: Injectable>(&self) -> Result<T>
    where
        Self: Sized,
    {
        T::inject(self)
    }
}

impl<T: Context> ContextExt for T {}

mod injected;
pub use injected::Injected;

mod middleware;
pub use middleware::Transaction;

mod request_metrics;
pub use request_metrics::RequestMetrics;

mod instance_id;
pub use instance_id::CurrentInstance;

mod user_id;
pub use user_id::{OptionalUserId, UserId};

mod require_permission;
pub use require_permission::*;

#[derive(Clone)]
pub struct AppState {
    pub database: Arc<Database>,
    pub source: Source,
    pub queue: Arc<Queue>,
    pub tokens: Arc<TokenService>,
    pub storage: Arc<FileBucket>,
    pub backups: Arc<BackupBucket>,
    pub panoramas_source: Arc<PanoramaSourceBucket>,
    pub panoramas: Arc<PanoramaBucket>,
    pub batch: Arc<BatchClient>,
    pub email: Arc<EmailService>,
    pub bbox_cache: BboxCache,
}

impl AppState {
    pub async fn new() -> Result<Self> {
        let database = Arc::new(Database::new().await?);
        let queue = Arc::new(Queue::new(&database)?);

        let jwt_secret = require_secret(EnvVar::JwtSecret)?;
        let tokens = Arc::new(TokenService::new(jwt_secret));

        let driver = create_driver()?;

        let files_bucket = get_secret_or(EnvVar::FilesBucket, "files");
        let storage = Arc::new(FileBucket::new(driver.clone(), files_bucket));

        let backups = Arc::new(BackupBucket::new(driver.clone())?);
        let panoramas_source = Arc::new(PanoramaSourceBucket::new(driver.clone())?);
        let panoramas = Arc::new(PanoramaBucket::new(driver.clone())?);
        let batch = Arc::new(BatchClient::new()?);
        let email_repo = Arc::new(EmailRepository::new(database.clone()));
        let email = Arc::new(EmailService::new(email_repo));
        let bbox_cache = Arc::new(RwLock::new(HashMap::new()));

        Ok(Self {
            database,
            source: Source::Web,
            queue,
            tokens,
            storage,
            backups,
            panoramas_source,
            panoramas,
            batch,
            email,
            bbox_cache,
        })
    }

    pub fn with_source(mut self, source: Source) -> Self {
        self.source = source;
        self
    }

    pub async fn session(&self) -> Result<Self> {
        let database = Arc::new(self.database.transact().await?);

        Ok(self.with_database(database))
    }

    // Starts a session that takes the write lock before the first read.
    //
    // Request handlers read before they write (permission checks, lookups),
    // and a deferred transaction would promote a stale WAL snapshot on the
    // first write, failing with BUSY_SNAPSHOT. CLI commands keep the deferred
    // session so a slow manual job does not hold the lock any earlier.
    pub async fn session_immediate(&self) -> Result<Self> {
        let database = Arc::new(self.database.transact_immediate().await?);

        Ok(self.with_database(database))
    }

    fn with_database(&self, database: Arc<Database>) -> Self {
        Self {
            database,
            source: self.source,
            queue: self.queue.clone(),
            tokens: self.tokens.clone(),
            storage: self.storage.clone(),
            backups: self.backups.clone(),
            panoramas_source: self.panoramas_source.clone(),
            panoramas: self.panoramas.clone(),
            batch: self.batch.clone(),
            email: self.email.clone(),
            bbox_cache: self.bbox_cache.clone(),
        }
    }

    pub async fn get_user_id(&self, req: &HttpRequest) -> Result<u64> {
        let header = match req.headers().get("Authorization") {
            Some(h) => h,
            None => return Err(Error::MissingAuthorizationHeader),
        };

        let value = match header.to_str() {
            Ok(v) => v,
            Err(_) => return Err(Error::BadAuthorizationHeader),
        };

        let payload = match value.strip_prefix("Bearer ") {
            Some(p) => p,
            None => return Err(Error::BadAuthorizationHeader),
        };

        let instance_id =
            if req.headers().contains_key("origin") || req.headers().contains_key("host") {
                let domain = get_request_domain(req)?;
                let instances = self.build::<InstanceService>()?;
                Some(instances.validate_instance(&domain).await?.id)
            } else {
                None
            };

        if payload.starts_with("tm_") {
            let tokens = self.build::<ApiTokenService>()?;
            let user_id = tokens.authenticate(payload).await?;

            if let Some(expected_instance_id) = instance_id {
                let users = self.build::<UserService>()?;
                let user = users
                    .get_user(user_id)
                    .await
                    .map_err(|_| Error::BadAuthToken)?;

                if user.instance_id != expected_instance_id {
                    return Err(Error::BadAuthToken);
                }
            }

            return Ok(user_id);
        }

        let token = match self.tokens.decode(payload) {
            Ok(t) => t,
            Err(_) => return Err(Error::BadAuthToken),
        };

        if let Some(expected_instance_id) = instance_id {
            if token.instance_id != Some(expected_instance_id) {
                return Err(Error::BadAuthToken);
            }
        }

        let user_id: u64 = match token.sub.parse() {
            Ok(id) => id,
            Err(_) => return Err(Error::BadAuthToken),
        };

        // TODO: check if user exists.

        Ok(user_id)
    }
}

impl Context for AppState {
    fn database(&self) -> Arc<Database> {
        self.database.clone()
    }

    fn source(&self) -> Source {
        self.source
    }

    fn queue(&self) -> Arc<Queue> {
        self.queue.clone()
    }

    fn tokens(&self) -> Arc<TokenService> {
        self.tokens.clone()
    }

    fn storage(&self) -> Arc<FileBucket> {
        self.storage.clone()
    }

    fn backups(&self) -> Arc<BackupBucket> {
        self.backups.clone()
    }

    fn panoramas_source(&self) -> Arc<PanoramaSourceBucket> {
        self.panoramas_source.clone()
    }

    #[allow(dead_code)]
    fn panoramas(&self) -> Arc<PanoramaBucket> {
        self.panoramas.clone()
    }

    fn batch(&self) -> Arc<BatchClient> {
        self.batch.clone()
    }

    fn email(&self) -> Arc<EmailService> {
        self.email.clone()
    }

    fn bbox_cache(&self) -> BboxCache {
        self.bbox_cache.clone()
    }
}
