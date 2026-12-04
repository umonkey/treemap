use crate::domain::tag::TreeTag;
use crate::domain::tree::{LatLon, TreeState};
use serde::{Deserialize, Serialize};
use std::cmp::min;

const DEFAULT_PAGE_SIZE: u64 = 50;

// The maximum number of trees that can be requested.
// Needs to be one more than the default page size to check if there are more trees to fetch.
const MAX_PAGE_SIZE: u64 = DEFAULT_PAGE_SIZE + 1;

#[derive(Debug, Serialize)]
pub struct FileUploadResponse {
    pub id: String,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AddTreePayload {
    pub points: Vec<LatLon>,
    pub species: String,
    pub notes: Option<String>,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    #[serde(default = "default_state")]
    pub state: TreeState,
    pub year: Option<i64>,
    pub address: Option<String>,
    #[serde(default)]
    pub files: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct MoveRequestPayload {
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Deserialize)]
pub struct ReplaceTreeRequestPayload {
    pub species: String,
    pub notes: Option<String>,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    pub state: TreeState,
    pub year: Option<i64>,
    #[serde(default)]
    pub files: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTreeRequestPayload {
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub species: Option<String>,
    pub notes: Option<String>,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    pub state: Option<TreeState>,
    pub year: Option<i64>,
    pub address: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTreePartialPayload {
    pub species: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCircumferencePayload {
    pub value: f64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateDiameterPayload {
    pub value: f64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateHeightPayload {
    pub value: f64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateLocationPayload {
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateStatePayload {
    pub value: TreeState,
    pub comment: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ThumbnailPayload {
    pub file: String,
}

#[derive(Debug, Deserialize)]
pub struct SetTagPayload {
    pub value: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TreeTagRead {
    pub key: String,
    pub value: String,
}

impl From<&TreeTag> for TreeTagRead {
    fn from(tag: &TreeTag) -> Self {
        Self {
            key: tag.key.clone(),
            value: tag.value.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TreeTagList {
    pub tags: Vec<TreeTagRead>,
}

impl TreeTagList {
    pub fn from_tags(tags: &[TreeTag]) -> Self {
        Self {
            tags: tags.iter().map(TreeTagRead::from).collect(),
        }
    }
}

// Reverse tag lookups are paged by tree id, not by offset.
const DEFAULT_TAG_PAGE_SIZE: u64 = 1000;
const MAX_TAG_PAGE_SIZE: u64 = 5000;

#[derive(Debug, Deserialize)]
pub struct TagListingQuery {
    pub after: Option<u64>,
    pub limit: Option<u64>,
}

impl TagListingQuery {
    pub fn get_after(&self) -> u64 {
        self.after.unwrap_or(0)
    }

    pub fn get_limit(&self) -> u64 {
        min(
            MAX_TAG_PAGE_SIZE,
            self.limit.unwrap_or(DEFAULT_TAG_PAGE_SIZE),
        )
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct TagValueRead {
    pub tree_id: String,
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct TagValueList {
    pub tags: Vec<TagValueRead>,
    pub next_cursor: Option<String>,
}

impl TagValueList {
    pub fn from_values(values: &[(u64, String)], next: Option<u64>) -> Self {
        let tags = values
            .iter()
            .map(|(tree_id, value)| TagValueRead {
                tree_id: tree_id.to_string(),
                value: value.clone(),
            })
            .collect();

        Self {
            tags,
            next_cursor: next.map(|id| id.to_string()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TreeIdList {
    pub ids: Vec<String>,
    pub next_cursor: Option<String>,
}

impl TreeIdList {
    pub fn from_ids(ids: &[u64], next: Option<u64>) -> Self {
        let ids = ids.iter().map(u64::to_string).collect();

        Self {
            ids,
            next_cursor: next.map(|id| id.to_string()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct ObservationRead {
    pub id: String,
    pub created_at: u64,
    pub created_by: String,
    pub bark_damage: bool,
    pub dry_branches: bool,
    pub leaking: bool,
    pub root_damage: bool,
    pub open_roots: bool,
    pub topping: bool,
    pub fungal_bodies: bool,
    pub vfork: bool,
    pub cavities: bool,
    pub vines: bool,
    pub nests: bool,
    pub nesting_boxes: bool,
    pub bug_holes: bool,
    pub inclined: bool,
}

impl ObservationRead {
    pub fn from_domain(obs: &crate::domain::observation::Observation) -> Self {
        Self {
            id: obs.id.to_string(),
            created_at: obs.created_at,
            created_by: obs.created_by.to_string(),
            bark_damage: obs.bark_damage,
            dry_branches: obs.dry_branches,
            leaking: obs.leaking,
            root_damage: obs.root_damage,
            open_roots: obs.open_roots,
            topping: obs.topping,
            fungal_bodies: obs.fungal_bodies,
            vfork: obs.vfork,
            cavities: obs.cavities,
            vines: obs.vines,
            nests: obs.nests,
            nesting_boxes: obs.nesting_boxes,
            bug_holes: obs.bug_holes,
            inclined: obs.inclined,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct AddObservationRequest {
    #[serde(default)]
    pub bark_damage: bool,
    #[serde(default)]
    pub dry_branches: bool,
    #[serde(default)]
    pub leaking: bool,
    #[serde(default)]
    pub root_damage: bool,
    #[serde(default)]
    pub open_roots: bool,
    #[serde(default)]
    pub topping: bool,
    #[serde(default)]
    pub fungal_bodies: bool,
    #[serde(default)]
    pub vfork: bool,
    #[serde(default)]
    pub cavities: bool,
    #[serde(default)]
    pub vines: bool,
    #[serde(default)]
    pub nests: bool,
    #[serde(default)]
    pub nesting_boxes: bool,
    #[serde(default)]
    pub bug_holes: bool,
    #[serde(default)]
    pub inclined: bool,
}

impl AddObservationRequest {
    pub fn to_flags(&self) -> crate::domain::observation::ObservationFlags {
        crate::domain::observation::ObservationFlags {
            bark_damage: self.bark_damage,
            dry_branches: self.dry_branches,
            leaking: self.leaking,
            root_damage: self.root_damage,
            open_roots: self.open_roots,
            topping: self.topping,
            fungal_bodies: self.fungal_bodies,
            vfork: self.vfork,
            cavities: self.cavities,
            vines: self.vines,
            nests: self.nests,
            nesting_boxes: self.nesting_boxes,
            bug_holes: self.bug_holes,
            inclined: self.inclined,
        }
    }
}

// Paging settings for new and updated tree listing.
#[derive(Debug, Deserialize)]
pub struct AddedTreesRequest {
    pub count: Option<u64>,
    pub skip: Option<u64>,
}

impl AddedTreesRequest {
    pub fn get_count(&self) -> u64 {
        min(MAX_PAGE_SIZE, self.count.unwrap_or(DEFAULT_PAGE_SIZE))
    }

    pub fn get_skip(&self) -> u64 {
        self.skip.unwrap_or(0)
    }
}

fn default_state() -> TreeState {
    TreeState::Unknown
}
