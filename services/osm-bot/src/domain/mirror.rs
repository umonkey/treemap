//! The local mirror of tree nodes known to OpenStreetMap.
//!
//! Ported from the application's OSM reader: Overpass returns a node list, the
//! mirror keeps their last known state, and rows that the next fetch does not
//! return are marked invisible.

use crate::infra::api::TreeRecord;
use crate::infra::database::BotDatabase;
use crate::infra::database::DbRow;
use crate::infra::osm::OsmElement;
use libsql::Value;
use log::debug;

const TABLE: &str = "osm_trees";
const DEFAULT_SPECIES: &str = "Unknown";

// OSM rounds to 7 decimal points, which is 1 cm accuracy.
// @docs https://support.garmin.com/en-US/?faq=hRMBoCTy5a7HqVkxukhHd8
pub fn osm_round_coord(coord: f64) -> f64 {
    (coord * 10_000_000.0).round() / 10_000_000.0
}

pub fn get_osm_genus(species: &str) -> Option<String> {
    if species.to_lowercase().contains("unknown") {
        return None;
    }

    species.split_whitespace().next().map(str::to_string)
}

pub fn get_osm_species(species: &str) -> Option<String> {
    if species.to_lowercase().contains("unknown") {
        return None;
    }

    if !species.contains(' ') {
        return None;
    }

    Some(species.to_string())
}

/// Build an Overpass query for all tree nodes in the given bbox.
///
/// The configured bbox is `[west, south, east, north]`, while Overpass expects
/// `(south, west, north, east)`.
pub fn build_overpass_query(bbox: [f64; 4]) -> String {
    let [west, south, east, north] = bbox;

    format!("[out:json];node[natural=tree]({south},{west},{north},{east});out meta;")
}

/// Build an Overpass query for all tree nodes in the named administrative region.
pub fn build_overpass_region_query(region: &str) -> String {
    let escaped = region.replace('\\', "\\\\").replace('"', "\\\"");

    format!(
        "[out:json];area[\"name\"=\"{escaped}\"][\"boundary\"=\"administrative\"]->.searchArea;node[natural=tree](area.searchArea);out meta;"
    )
}

/// Whether any field the bot propagates differs between the two records.
pub fn has_changes(old: &OsmTreeRecord, new: &OsmTreeRecord) -> bool {
    old.lat != new.lat
        || old.lon != new.lon
        || old.species != new.species
        || old.height.unwrap_or(0.0) != new.height.unwrap_or(0.0)
        || old.circumference.unwrap_or(0.0) != new.circumference.unwrap_or(0.0)
        || old.diameter_crown.unwrap_or(0.0) != new.diameter_crown.unwrap_or(0.0)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OsmTreeRecord {
    pub id: u64,
    pub lat: f64,
    pub lon: f64,
    pub genus: Option<String>,
    pub species: Option<String>,
    pub species_wikidata: Option<String>,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter_crown: Option<f64>,
    pub image: Option<String>,
    pub version: u64,
    pub timestamp: String,
    pub user_id: u64,
    pub user_name: String,
    pub visible: bool,
    pub last_seen_at: Option<u64>,
}

impl OsmTreeRecord {
    pub fn get_species(&self) -> String {
        if let Some(value) = &self.species {
            return value.to_string();
        }

        if let Some(value) = &self.genus {
            return value.to_string();
        }

        DEFAULT_SPECIES.to_string()
    }

    /// Builds the OSM view of an application tree for a push.
    pub fn from_tree(tree: &TreeRecord, osm_id: u64) -> Self {
        Self {
            id: osm_id,
            lat: osm_round_coord(tree.lat),
            lon: osm_round_coord(tree.lon),
            genus: get_osm_genus(&tree.species),
            species: get_osm_species(&tree.species),
            species_wikidata: None,
            height: tree.height,
            circumference: tree.circumference,
            diameter_crown: tree.diameter,
            image: None,
            version: 0,
            timestamp: String::new(),
            user_id: 0,
            user_name: String::new(),
            visible: true,
            last_seen_at: None,
        }
    }

    pub fn from_overpass(node: &serde_json::Value) -> Option<Self> {
        let id = node["id"].as_u64()?;
        let lat = node["lat"].as_f64()?;
        let lon = node["lon"].as_f64()?;
        let tags = node["tags"].as_object()?;

        if tags.get("natural").and_then(|value| value.as_str()) != Some("tree") {
            debug!("Node is not a tree: {id:?}");

            return None;
        }

        Some(Self {
            id,
            lat,
            lon,
            genus: Self::get_string(tags, "genus"),
            species: Self::get_string(tags, "species"),
            species_wikidata: Self::get_string(tags, "species:wikidata"),
            height: Self::get_size(tags, "height", id),
            circumference: Self::get_size(tags, "circumference", id),
            diameter_crown: Self::get_size(tags, "diameter_crown", id),
            image: Self::get_string(tags, "image"),
            version: node["version"].as_u64()?,
            timestamp: node["timestamp"].as_str()?.to_string(),
            user_id: node["uid"].as_u64()?,
            user_name: node["user"].as_str()?.to_string(),
            visible: true,
            last_seen_at: None,
        })
    }

    pub fn from_row(row: &DbRow) -> anyhow::Result<Self> {
        Ok(Self {
            id: row.integer("id")? as u64,
            lat: row.real("lat")?,
            lon: row.real("lon")?,
            genus: row.optional_text("genus")?,
            species: row.optional_text("species")?,
            species_wikidata: row.optional_text("species_wikidata")?,
            height: row.optional_real("height")?,
            circumference: row.optional_real("circumference")?,
            diameter_crown: row.optional_real("diameter_crown")?,
            image: row.optional_text("image")?,
            version: row.integer("version")? as u64,
            timestamp: row.text("timestamp")?,
            user_id: row.integer("user_id")? as u64,
            user_name: row.text("user_name")?,
            visible: row.boolean("visible")?,
            last_seen_at: row
                .optional_integer("last_seen_at")?
                .map(|value| value as u64),
        })
    }

    fn params(&self) -> Vec<Value> {
        vec![
            Value::from(self.id as i64),
            Value::from(self.lat),
            Value::from(self.lon),
            Value::from(self.genus.clone()),
            Value::from(self.species.clone()),
            Value::from(self.species_wikidata.clone()),
            Value::from(self.height),
            Value::from(self.circumference),
            Value::from(self.diameter_crown),
            Value::from(self.image.clone()),
            Value::from(self.version as i64),
            Value::from(self.timestamp.clone()),
            Value::from(self.user_id as i64),
            Value::from(self.user_name.clone()),
            Value::from(self.visible),
            Value::from(self.last_seen_at.map(|value| value as i64)),
        ]
    }

    fn parse_size(value: &str) -> Option<f64> {
        let value = value.trim();

        if let Ok(parsed) = value.parse::<f64>() {
            return Some(parsed);
        }

        if let Some(value) = value.strip_suffix('m') {
            return value.trim().parse::<f64>().ok();
        }

        None
    }

    fn get_size(
        tags: &serde_json::Map<String, serde_json::Value>,
        key: &str,
        node_id: u64,
    ) -> Option<f64> {
        let raw = tags.get(key)?.as_str()?;

        match Self::parse_size(raw) {
            Some(value) => Some(value),
            None => {
                debug!("Cannot parse {key} for node {node_id}: {raw:?}");

                None
            }
        }
    }

    fn get_string(tags: &serde_json::Map<String, serde_json::Value>, key: &str) -> Option<String> {
        tags.get(key)?.as_str().map(|value| value.to_string())
    }
}

impl From<&OsmElement> for OsmTreeRecord {
    fn from(element: &OsmElement) -> Self {
        Self {
            id: element.id,
            lat: element.lat,
            lon: element.lon,
            genus: element.tags.get("genus").cloned(),
            species: element.tags.get("species").cloned(),
            species_wikidata: None,
            height: element
                .tags
                .get("height")
                .and_then(|value| Self::parse_size(value)),
            circumference: element
                .tags
                .get("circumference")
                .and_then(|value| Self::parse_size(value)),
            diameter_crown: element
                .tags
                .get("diameter_crown")
                .and_then(|value| Self::parse_size(value)),
            image: element.tags.get("image").cloned(),
            version: element.version,
            timestamp: element.timestamp.clone(),
            user_id: element.uid,
            user_name: element.user.clone(),
            visible: true,
            last_seen_at: None,
        }
    }
}

#[derive(Clone)]
pub struct MirrorRepository {
    db: BotDatabase,
}

impl MirrorRepository {
    pub fn new(db: &BotDatabase) -> Self {
        Self { db: db.clone() }
    }

    pub async fn get(&self, id: u64) -> anyhow::Result<Option<OsmTreeRecord>> {
        let row = self
            .db
            .fetch_one(
                &format!("SELECT * FROM {TABLE} WHERE id = ?"),
                vec![Value::from(id as i64)],
            )
            .await?;

        row.map(|row| OsmTreeRecord::from_row(&row)).transpose()
    }

    pub async fn upsert(&self, record: &OsmTreeRecord) -> anyhow::Result<()> {
        let sql = format!(
            "INSERT INTO {TABLE} \
             (id, lat, lon, genus, species, species_wikidata, height, circumference, \
              diameter_crown, image, version, timestamp, user_id, user_name, visible, last_seen_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
              lat = excluded.lat, lon = excluded.lon, genus = excluded.genus, \
              species = excluded.species, species_wikidata = excluded.species_wikidata, \
              height = excluded.height, circumference = excluded.circumference, \
              diameter_crown = excluded.diameter_crown, image = excluded.image, \
              version = excluded.version, timestamp = excluded.timestamp, \
              user_id = excluded.user_id, user_name = excluded.user_name, \
              visible = excluded.visible, last_seen_at = excluded.last_seen_at"
        );

        self.db.execute(&sql, record.params()).await?;

        Ok(())
    }

    pub fn build_region_query(region: &str) -> String {
        build_overpass_region_query(region)
    }

    /// Rows whose last fetch attempt did not see them are gone.
    pub async fn mark_invisible_before(&self, timestamp: u64) -> anyhow::Result<u64> {
        let sql = format!(
            "UPDATE {TABLE} SET visible = 0 \
             WHERE last_seen_at IS NULL OR last_seen_at < ?"
        );

        self.db
            .execute(&sql, vec![Value::from(timestamp as i64)])
            .await
    }

    pub async fn all(&self) -> anyhow::Result<Vec<OsmTreeRecord>> {
        let sql = format!("SELECT * FROM {TABLE} ORDER BY id");
        let rows = self.db.fetch(&sql, Vec::new()).await?;

        rows.iter().map(OsmTreeRecord::from_row).collect()
    }

    /// Rows in the bbox whose last fetch attempt did not see them are gone.
    pub async fn mark_invisible_before_in_bbox(
        &self,
        timestamp: u64,
        bbox: [f64; 4],
    ) -> anyhow::Result<u64> {
        let [west, south, east, north] = bbox;
        let sql = format!(
            "UPDATE {TABLE} SET visible = 0 \
             WHERE (last_seen_at IS NULL OR last_seen_at < ?) \
             AND lat BETWEEN ? AND ? AND lon BETWEEN ? AND ?"
        );

        self.db
            .execute(
                &sql,
                vec![
                    Value::from(timestamp as i64),
                    Value::from(south),
                    Value::from(north),
                    Value::from(west),
                    Value::from(east),
                ],
            )
            .await
    }

    pub async fn all_in_bbox(&self, bbox: [f64; 4]) -> anyhow::Result<Vec<OsmTreeRecord>> {
        let [west, south, east, north] = bbox;
        let sql = format!(
            "SELECT * FROM {TABLE} \
             WHERE lat BETWEEN ? AND ? AND lon BETWEEN ? AND ? ORDER BY id"
        );

        let rows = self
            .db
            .fetch(
                &sql,
                vec![
                    Value::from(south),
                    Value::from(north),
                    Value::from(west),
                    Value::from(east),
                ],
            )
            .await?;

        rows.iter().map(OsmTreeRecord::from_row).collect()
    }

    pub async fn mark_as_deleted(&self, id: u64) -> anyhow::Result<()> {
        self.db
            .execute(
                &format!("UPDATE {TABLE} SET visible = 0, version = version + 1 WHERE id = ?"),
                vec![Value::from(id as i64)],
            )
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::database::BotDatabase;
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::Ordering;

    static TEST_DB_COUNTER: AtomicU64 = AtomicU64::new(0);

    async fn setup() -> (BotDatabase, MirrorRepository) {
        let id = TEST_DB_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("osm-bot-mirror-{}-{id}.sqlite", std::process::id()));

        let _ = std::fs::remove_file(&path);

        let db = BotDatabase::open(path.to_str().expect("Invalid test path."))
            .await
            .expect("Cannot open the test database.");
        let mirror = MirrorRepository::new(&db);

        (db, mirror)
    }

    fn node(id: u64, lat: f64, lon: f64) -> OsmTreeRecord {
        OsmTreeRecord {
            id,
            lat,
            lon,
            species: Some("Platanus orientalis".to_string()),
            version: 3,
            timestamp: "2026-01-01T00:00:00Z".to_string(),
            user_id: 7,
            user_name: "Mapper".to_string(),
            visible: true,
            ..Default::default()
        }
    }

    #[test]
    fn parses_sizes_with_units() {
        assert_eq!(OsmTreeRecord::parse_size("6.5"), Some(6.5));
        assert_eq!(OsmTreeRecord::parse_size("6.5m"), Some(6.5));
        assert_eq!(OsmTreeRecord::parse_size("6.5 m"), Some(6.5));
        assert_eq!(OsmTreeRecord::parse_size("invalid"), None);
    }

    #[test]
    fn builds_the_overpass_query_in_south_west_north_east_order() {
        assert_eq!(
            build_overpass_query([44.0, 40.0, 44.5, 40.5]),
            "[out:json];node[natural=tree](40,44,40.5,44.5);out meta;"
        );
    }

    #[test]
    fn builds_the_overpass_region_query_and_escapes_quotes() {
        assert_eq!(
            build_overpass_region_query("Yerevan"),
            r#"[out:json];area["name"="Yerevan"]["boundary"="administrative"]->.searchArea;node[natural=tree](area.searchArea);out meta;"#
        );
        assert_eq!(
            build_overpass_region_query(r#"A "B"\C"#),
            r#"[out:json];area["name"="A \"B\"\\C"]["boundary"="administrative"]->.searchArea;node[natural=tree](area.searchArea);out meta;"#
        );
    }

    #[test]
    fn species_mapping_matches_the_application() {
        assert_eq!(
            get_osm_genus("Platanus orientalis"),
            Some("Platanus".to_string())
        );
        assert_eq!(
            get_osm_species("Platanus orientalis"),
            Some("Platanus orientalis".to_string())
        );
        assert_eq!(get_osm_genus("Unknown"), None);
        assert_eq!(get_osm_species("Platanus"), None);
    }

    #[test]
    fn detects_changed_fields() {
        let old = node(1, 40.0, 44.0);
        let mut new = old.clone();

        assert!(!has_changes(&old, &new));

        new.height = Some(6.0);
        assert!(has_changes(&old, &new));
    }

    #[tokio::test]
    async fn upserts_and_marks_unseen_rows_invisible_inside_the_bbox() {
        let (_db, mirror) = setup().await;

        mirror.upsert(&node(1, 40.1, 44.1)).await.expect("Upsert.");
        mirror.upsert(&node(2, 50.0, 50.0)).await.expect("Upsert.");

        mirror
            .mark_invisible_before_in_bbox(200, [44.0, 40.0, 44.5, 40.5])
            .await
            .expect("Mark invisible.");

        let inside = mirror
            .all_in_bbox([44.0, 40.0, 44.5, 40.5])
            .await
            .expect("Query failed.");

        assert_eq!(inside.len(), 1);
        assert!(!inside[0].visible);

        let outside = mirror.get(2).await.expect("Query failed.");
        assert!(outside.expect("Missing row.").visible);
    }

    #[tokio::test]
    async fn upserts_and_marks_all_unseen_rows_invisible() {
        let (_db, mirror) = setup().await;

        let mut seen = node(1, 40.1, 44.1);
        seen.last_seen_at = Some(250);

        let mut unseen = node(2, 50.0, 50.0);
        unseen.last_seen_at = Some(100);

        mirror.upsert(&seen).await.expect("Upsert seen.");
        mirror.upsert(&unseen).await.expect("Upsert unseen.");
        mirror
            .upsert(&node(3, 51.0, 51.0))
            .await
            .expect("Upsert null.");

        let changed = mirror
            .mark_invisible_before(200)
            .await
            .expect("Mark invisible.");
        assert_eq!(changed, 2);

        let all = mirror.all().await.expect("Query failed.");
        assert_eq!(all.len(), 3);
        assert!(all[0].visible);
        assert!(!all[1].visible);
        assert!(!all[2].visible);
    }
}
