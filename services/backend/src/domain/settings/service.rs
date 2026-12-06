use super::schemas::*;
use crate::domain::instance::InstanceService;
use crate::domain::tree::TreeRepository;
use crate::domain::user::UserRepository;
use crate::infra::queue::Queue;
use crate::services::queue_consumer::UpdateUserpicMessage;
use crate::services::{BboxCache, Context, Injectable};
use crate::types::{Error, Result};
use log::info;
use std::sync::Arc;
use std::time::{Duration, Instant};

const BBOX_CACHE_TTL: Duration = Duration::from_secs(3600);

pub struct SettingsService {
    users: Arc<UserRepository>,
    queue: Arc<Queue>,
}

impl SettingsService {
    pub async fn update(&self, req: UpdateSettingsRequest) -> Result<()> {
        let user = self
            .users
            .get(req.user_id)
            .await?
            .ok_or(Error::UserNotFound)?;

        let display_name = req.name.as_deref().unwrap_or(&user.name);

        if let Some(name) = &req.name {
            self.users.update_name(req.user_id, name).await?;
            info!("User {} ({}) updated their name.", user.id, display_name);
        }

        if let Some(file_id) = &req.picture {
            let file_id = file_id.parse::<u64>().map_err(|_| Error::BadImage)?;

            let message = UpdateUserpicMessage {
                user_id: req.user_id,
                file_id,
            };

            self.queue.push(&message.encode()).await?;
            info!("User {} ({}) updated their picture.", user.id, display_name);
        }

        Ok(())
    }
}

impl Injectable for SettingsService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            users: Arc::new(ctx.build::<UserRepository>()?),
            queue: ctx.queue(),
        })
    }
}

pub struct AppSettingsService {
    instances: Arc<InstanceService>,
    trees: Arc<TreeRepository>,
    bbox_cache: BboxCache,
}

impl AppSettingsService {
    pub async fn get(&self, domain: &str, is_authenticated: bool) -> Result<Settings> {
        let instance = self.instances.validate_instance(domain).await?;
        let bbox = if instance.is_private && !is_authenticated {
            None
        } else {
            self.get_bbox(instance.id).await?
        };

        Ok(Settings {
            name: instance.name.clone(),
            description: instance.description.clone(),
            bbox,
            is_private: instance.is_private,
        })
    }

    async fn get_bbox(&self, instance_id: u64) -> Result<Option<[f64; 4]>> {
        if let Ok(cache) = self.bbox_cache.read() {
            if let Some((cached_at, bbox)) = cache.get(&instance_id) {
                if cached_at.elapsed() < BBOX_CACHE_TTL {
                    return Ok(*bbox);
                }
            }
        }

        let bbox = self.trees.get_active_bbox(instance_id).await?;

        if self.trees.count(instance_id).await? >= 20 {
            if let Ok(mut cache) = self.bbox_cache.write() {
                cache.insert(instance_id, (Instant::now(), bbox));
            }
        }

        Ok(bbox)
    }
}

impl Injectable for AppSettingsService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            instances: Arc::new(ctx.build::<InstanceService>()?),
            trees: Arc::new(ctx.build::<TreeRepository>()?),
            bbox_cache: ctx.bbox_cache(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::tree::{Tree, TreeState};
    use crate::infra::database::Value;
    use crate::services::{AppState, ContextExt};

    async fn setup() -> (AppState, Arc<AppSettingsService>) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        state
            .database()
            .execute_sql(
                "INSERT INTO instances (domain, name, description, email, enabled) VALUES (?, ?, ?, ?, 1)",
                &[
                    Value::from("example.com".to_string()),
                    Value::from("Example Trees".to_string()),
                    Value::from("A test instance.".to_string()),
                    Value::from("test@example.com".to_string()),
                ],
            )
            .await
            .expect("Error inserting an instance.");

        let service = Arc::new(
            state
                .build::<AppSettingsService>()
                .expect("Error creating AppSettingsService"),
        );

        (state, service)
    }

    #[tokio::test]
    async fn test_get_settings_with_trees() {
        let (state, service) = setup().await;

        let instance = service
            .instances
            .validate_instance("example.com")
            .await
            .expect("Error loading instance.");

        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository");

        for (id, lat, lon) in [(1001, 40.1, 44.5), (1002, 40.2, 44.6)] {
            trees
                .add(&Tree {
                    id,
                    instance_id: instance.id,
                    lat,
                    lon,
                    state: TreeState::Alive,
                    ..Default::default()
                })
                .await
                .expect("Error adding tree.");
        }

        let settings = service
            .get("example.com", false)
            .await
            .expect("Error getting settings.");

        assert_eq!(settings.name, "Example Trees");
        assert_eq!(settings.description.as_deref(), Some("A test instance."));
        assert_eq!(settings.bbox, Some([44.5, 40.1, 44.6, 40.2]));
        assert!(!settings.is_private);

        // Small instances (< 20 trees) are not cached, so new trees take effect immediately.
        trees
            .add(&Tree {
                id: 1003,
                instance_id: instance.id,
                lat: 41.0,
                lon: 45.0,
                state: TreeState::Alive,
                ..Default::default()
            })
            .await
            .expect("Error adding tree.");

        let updated = service
            .get("example.com", false)
            .await
            .expect("Error getting updated settings.");

        assert_eq!(updated.bbox, Some([44.5, 40.1, 45.0, 41.0]));

        // Once >= 20 trees exist, subsequent calls within TTL return the cached bbox.
        for i in 0..17_u64 {
            trees
                .add(&Tree {
                    id: 1004 + i,
                    instance_id: instance.id,
                    lat: 40.15,
                    lon: 44.55,
                    state: TreeState::Alive,
                    ..Default::default()
                })
                .await
                .expect("Error adding clustered tree.");
        }

        let before_cache = service
            .get("example.com", false)
            .await
            .expect("Error priming bbox cache.");

        trees
            .add(&Tree {
                id: 1099,
                instance_id: instance.id,
                lat: 42.0,
                lon: 46.0,
                state: TreeState::Alive,
                ..Default::default()
            })
            .await
            .expect("Error adding extra tree.");

        let cached = service
            .get("example.com", false)
            .await
            .expect("Error getting cached settings.");

        assert_eq!(cached.bbox, before_cache.bbox);
    }

    #[tokio::test]
    async fn test_get_unknown_instance() {
        let (_state, service) = setup().await;

        let result = service.get("unknown.example.com", false).await;

        assert!(matches!(result, Err(Error::InstanceNotFound)));
    }

    #[tokio::test]
    async fn test_get_settings_without_trees() {
        let (state, service) = setup().await;

        state
            .database()
            .execute_sql(
                "INSERT INTO instances (domain, name, description, email, enabled) VALUES (?, ?, ?, ?, 1)",
                &[
                    Value::from("empty.example.com".to_string()),
                    Value::from("Empty Instance".to_string()),
                    Value::from("An instance without trees.".to_string()),
                    Value::from("test@example.com".to_string()),
                ],
            )
            .await
            .expect("Error inserting an instance.");

        let settings = service
            .get("empty.example.com", false)
            .await
            .expect("Error getting settings.");

        assert_eq!(settings.name, "Empty Instance");
        assert_eq!(settings.bbox, None);
        assert!(!settings.is_private);
    }

    #[tokio::test]
    async fn test_get_settings_private_instance_omits_bbox_when_unauthenticated() {
        let (state, service) = setup().await;

        state
            .database()
            .execute_sql(
                "INSERT INTO instances (domain, name, description, email, enabled, is_private) VALUES (?, ?, ?, ?, 1, 1)",
                &[
                    Value::from("private.example.com".to_string()),
                    Value::from("Private Trees".to_string()),
                    Value::from("A private instance.".to_string()),
                    Value::from("test@example.com".to_string()),
                ],
            )
            .await
            .expect("Error inserting a private instance.");

        let instance = service
            .instances
            .validate_instance("private.example.com")
            .await
            .expect("Error loading private instance.");

        let trees = state
            .build::<TreeRepository>()
            .expect("Error creating TreeRepository");

        for (id, lat, lon) in [(2001, 40.1, 44.5), (2002, 40.2, 44.6)] {
            trees
                .add(&Tree {
                    id,
                    instance_id: instance.id,
                    lat,
                    lon,
                    state: TreeState::Alive,
                    ..Default::default()
                })
                .await
                .expect("Error adding tree.");
        }

        let guest_settings = service
            .get("private.example.com", false)
            .await
            .expect("Error getting guest settings.");

        assert!(guest_settings.is_private);
        assert_eq!(guest_settings.bbox, None);

        let auth_settings = service
            .get("private.example.com", true)
            .await
            .expect("Error getting authenticated settings.");

        assert!(auth_settings.is_private);
        assert_eq!(auth_settings.bbox, Some([44.5, 40.1, 44.6, 40.2]));
    }
}
