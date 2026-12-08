use super::models::WaterSource;
use super::schemas::*;
use crate::domain::journal::{Action, Change, EntityKind, JournalService};
use crate::domain::water::{WaterRepository, WaterStatus};
use crate::services::{Context, Injectable};
use crate::types::*;
use crate::utils::{get_timestamp, get_unique_id};
use std::sync::Arc;

pub struct WaterService {
    sources: Arc<WaterRepository>,
    journal: Arc<JournalService>,
}

impl WaterService {
    pub async fn add_source(&self, req: AddWaterRequest) -> Result<WaterSource> {
        let source = WaterSource {
            id: get_unique_id()?,
            instance_id: req.instance_id,
            created_at: get_timestamp(),
            created_by: req.user_id,
            updated_at: get_timestamp(),
            lat: req.lat,
            lon: req.lon,
            status: WaterStatus::Operational,
        };

        self.sources.add(&source).await?;

        self.journal
            .record(
                EntityKind::WaterSource,
                source.id,
                Action::Created,
                req.user_id,
                None,
                vec![
                    Change::number("lat", None, source.lat),
                    Change::number("lon", None, source.lon),
                    Change::text("status", None, source.status.as_str()),
                ],
            )
            .await?;

        Ok(source)
    }

    pub async fn update_source(&self, req: UpdateWaterRequest) -> Result<WaterSource> {
        if req.lat.is_some() != req.lon.is_some() {
            return Err(Error::BadRequestMessage(
                "Both lat and lon are required when moving a water source.".to_string(),
            ));
        }

        let old = self
            .sources
            .get(req.id)
            .await?
            .ok_or(Error::WaterNotFound)?;

        if old.instance_id != req.instance_id {
            return Err(Error::WaterNotFound);
        }

        let status = match req.status.as_deref() {
            Some(value) => WaterStatus::parse(value).ok_or_else(|| {
                Error::BadRequestMessage(format!("Unknown water status: {value}"))
            })?,
            None => old.status,
        };

        let source = WaterSource {
            id: old.id,
            instance_id: old.instance_id,
            created_at: old.created_at,
            created_by: old.created_by,
            updated_at: get_timestamp(),
            lat: req.lat.unwrap_or(old.lat),
            lon: req.lon.unwrap_or(old.lon),
            status,
        };

        let mut changes = Vec::new();

        if source.lat != old.lat {
            changes.push(Change::number("lat", Some(old.lat), source.lat));
        }

        if source.lon != old.lon {
            changes.push(Change::number("lon", Some(old.lon), source.lon));
        }

        if source.status != old.status {
            changes.push(Change::text(
                "status",
                Some(old.status.as_str()),
                source.status.as_str(),
            ));
        }

        self.sources.update(&source).await?;

        if !changes.is_empty() {
            self.journal
                .record(
                    EntityKind::WaterSource,
                    source.id,
                    Action::Updated,
                    req.user_id,
                    None,
                    changes,
                )
                .await?;
        }

        Ok(source)
    }

    pub async fn get_source(&self, instance_id: u64, id: u64) -> Result<WaterSource> {
        let source = self.sources.get(id).await?.ok_or(Error::WaterNotFound)?;

        if source.instance_id != instance_id {
            return Err(Error::WaterNotFound);
        }

        Ok(source)
    }

    pub async fn get_sources(
        &self,
        instance_id: u64,
        request: &GetWaterRequest,
    ) -> Result<Vec<WaterSource>> {
        let mut sources = self
            .sources
            .get_by_bounds(instance_id, request.into())
            .await?;

        sources.retain(|s| s.status != WaterStatus::Gone);

        Ok(sources)
    }
}

impl Injectable for WaterService {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            sources: Arc::new(ctx.build::<WaterRepository>()?),
            journal: Arc::new(ctx.build::<JournalService>()?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::AppState;
    use crate::services::ContextExt;

    async fn setup() -> (Arc<WaterService>, Arc<JournalService>) {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let service = Arc::new(
            state
                .build::<WaterService>()
                .expect("Error creating WaterService"),
        );

        let journal = Arc::new(
            state
                .build::<JournalService>()
                .expect("Error creating JournalService"),
        );

        (service, journal)
    }

    async fn add_source(service: &WaterService) -> WaterSource {
        service
            .add_source(AddWaterRequest {
                instance_id: 1,
                lat: 40.0,
                lon: 44.0,
                user_id: 1,
            })
            .await
            .expect("Error adding water source.")
    }

    #[tokio::test]
    async fn test_add_and_get_by_bounds() {
        let (service, _) = setup().await;

        add_source(&service).await;

        let sources = service
            .get_sources(
                1,
                &GetWaterRequest {
                    n: 45.0,
                    e: 45.0,
                    s: 35.0,
                    w: 35.0,
                },
            )
            .await
            .expect("Error getting water sources.");

        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].status, WaterStatus::Operational);
    }

    #[tokio::test]
    async fn test_gone_filtering() {
        let (service, _) = setup().await;

        add_source(&service).await;

        service
            .sources
            .add(&WaterSource {
                id: get_unique_id().expect("Error generating id."),
                instance_id: 1,
                created_at: get_timestamp(),
                created_by: 1,
                updated_at: get_timestamp(),
                lat: 40.1,
                lon: 44.1,
                status: WaterStatus::Gone,
            })
            .await
            .expect("Error adding gone water source.");

        let sources = service
            .get_sources(
                1,
                &GetWaterRequest {
                    n: 45.0,
                    e: 45.0,
                    s: 35.0,
                    w: 35.0,
                },
            )
            .await
            .expect("Error getting water sources.");

        assert_eq!(sources.len(), 1);
        assert_eq!(sources[0].status, WaterStatus::Operational);
    }

    #[tokio::test]
    async fn test_add_records_a_created_journal_entry() {
        let (service, journal) = setup().await;

        let source = add_source(&service).await;

        let changes = journal
            .water_history(source.id, None, None)
            .await
            .expect("Error getting water history.");

        assert_eq!(changes.len(), 3);

        let fields: Vec<&str> = changes.iter().map(|change| change.field.as_str()).collect();
        assert!(fields.contains(&"lat"));
        assert!(fields.contains(&"lon"));
        assert!(fields.contains(&"status"));
    }

    #[tokio::test]
    async fn test_move_preserves_status_and_records_coordinates() {
        let (service, journal) = setup().await;
        let source = add_source(&service).await;

        let updated = service
            .update_source(UpdateWaterRequest {
                id: source.id,
                instance_id: 1,
                lat: Some(41.0),
                lon: Some(45.0),
                status: None,
                user_id: 2,
            })
            .await
            .expect("Error moving water source.");

        assert_eq!(updated.lat, 41.0);
        assert_eq!(updated.lon, 45.0);
        assert_eq!(updated.status, WaterStatus::Operational);

        let changes = journal
            .water_history(source.id, None, None)
            .await
            .expect("Error getting water history.");

        let fields: Vec<&str> = changes.iter().map(|change| change.field.as_str()).collect();
        assert_eq!(changes.len(), 5);
        assert!(fields.contains(&"lat"));
        assert!(fields.contains(&"lon"));
    }

    #[tokio::test]
    async fn test_update_status_records_a_journal_entry() {
        let (service, journal) = setup().await;
        let source = add_source(&service).await;

        let updated = service
            .update_source(UpdateWaterRequest {
                id: source.id,
                instance_id: 1,
                lat: None,
                lon: None,
                status: Some("dead".to_string()),
                user_id: 2,
            })
            .await
            .expect("Error updating water status.");

        assert_eq!(updated.lat, 40.0);
        assert_eq!(updated.lon, 44.0);
        assert_eq!(updated.status, WaterStatus::Dead);

        let changes = journal
            .water_history(source.id, None, None)
            .await
            .expect("Error getting water history.");

        let status = changes
            .iter()
            .find(|change| change.field == "status")
            .expect("Expected a status change.");
        assert_eq!(status.new_value.as_deref(), Some("dead"));
        assert_eq!(changes.len(), 4);
    }

    #[tokio::test]
    async fn test_update_rejects_a_lone_coordinate() {
        let (service, _) = setup().await;
        let source = add_source(&service).await;

        for (lat, lon) in [(Some(41.0), None), (None, Some(45.0))] {
            let result = service
                .update_source(UpdateWaterRequest {
                    id: source.id,
                    instance_id: 1,
                    lat,
                    lon,
                    status: None,
                    user_id: 2,
                })
                .await;

            assert!(matches!(result, Err(Error::BadRequestMessage(_))));
        }
    }

    #[tokio::test]
    async fn test_update_rejects_an_unknown_status() {
        let (service, _) = setup().await;
        let source = add_source(&service).await;

        let result = service
            .update_source(UpdateWaterRequest {
                id: source.id,
                instance_id: 1,
                lat: None,
                lon: None,
                status: Some("broken".to_string()),
                user_id: 2,
            })
            .await;

        assert!(matches!(result, Err(Error::BadRequestMessage(_))));
    }
}
