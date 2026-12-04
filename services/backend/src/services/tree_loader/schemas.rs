use serde::Serialize;

use crate::actions::file::FileRead;
use crate::actions::tree::TreeTagRead;
use crate::actions::user::UserRead;
use crate::domain::tag::TreeTag;
use crate::domain::tree::Tree;
use crate::domain::user::User;

#[derive(Clone, Debug, Default, Serialize)]
pub struct TreeRead {
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    pub species: String,
    pub notes: Option<String>,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    pub state: String,
    pub added_at: u64,
    pub added_by: String,
    pub updated_at: u64,
    pub thumbnail_url: Option<String>,
    pub year: Option<i64>,
    pub address: Option<String>,
    pub like_count: i64,
    pub replaces: Option<String>,
    pub replaced_by: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct TreeList {
    pub trees: Vec<TreeRead>,
    pub users: Vec<UserRead>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SingleTreeResponse {
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    pub species: String,
    pub notes: Option<String>,
    pub height: Option<f64>,
    pub circumference: Option<f64>,
    pub diameter: Option<f64>,
    pub state: String,
    pub added_at: u64,
    pub updated_at: u64,
    pub added_by: String,
    pub address: Option<String>,
    pub thumbnail_url: Option<String>,
    pub year: Option<i64>,
    pub like_count: i64,
    pub comment_count: u64,
    pub files: Vec<FileRead>,
    pub users: Vec<UserRead>,
    pub tags: Vec<TreeTagRead>,
    pub replaces: Option<String>,
    pub replaced_by: Option<String>,
}

impl TreeList {
    pub fn from_trees(trees: &[Tree]) -> Self {
        let items = trees.iter().map(TreeRead::from_tree).collect();

        Self {
            trees: items,
            users: vec![],
            next_cursor: None,
        }
    }

    pub fn with_users(&self, users: &[User]) -> Self {
        let records = users.iter().map(UserRead::from).collect();

        Self {
            users: records,
            trees: self.trees.clone(),
            next_cursor: self.next_cursor.clone(),
        }
    }

    pub fn with_next_cursor(mut self, next_cursor: Option<String>) -> Self {
        self.next_cursor = next_cursor;
        self
    }
}

impl TreeRead {
    pub fn from_tree(tree: &Tree) -> Self {
        TreeRead {
            id: tree.id.to_string(),
            lat: tree.lat,
            lon: tree.lon,
            species: tree.species.clone(),
            notes: tree.notes.clone(),
            height: tree.height,
            circumference: tree.circumference,
            diameter: tree.diameter,
            state: tree.state.as_str().to_string(),
            added_at: tree.added_at,
            added_by: tree.added_by.to_string(),
            updated_at: tree.updated_at,
            thumbnail_url: None,
            year: tree.year,
            address: tree.address.clone(),
            like_count: tree.like_count,
            replaces: tree.replaces.map(|value| value.to_string()),
            replaced_by: tree.replaced_by.map(|value| value.to_string()),
        }
    }
}

impl SingleTreeResponse {
    pub fn from_tree(
        tree: &Tree,
        files: &[FileRead],
        users: &[User],
        tags: &[TreeTag],
    ) -> SingleTreeResponse {
        let users = users.iter().map(UserRead::from).collect();
        let tags = tags.iter().map(TreeTagRead::from).collect();

        SingleTreeResponse {
            id: tree.id.to_string(),
            lat: tree.lat,
            lon: tree.lon,
            species: tree.species.clone(),
            notes: tree.notes.clone(),
            height: tree.height,
            circumference: tree.circumference,
            diameter: tree.diameter,
            state: tree.state.as_str().to_string(),
            added_at: tree.added_at,
            updated_at: tree.updated_at,
            added_by: tree.added_by.to_string(),
            address: tree.address.clone(),
            thumbnail_url: None,
            year: tree.year,
            like_count: tree.like_count,
            comment_count: tree.comment_count,
            replaces: Self::itos(tree.replaces),
            replaced_by: Self::itos(tree.replaced_by),
            files: files.to_vec(),
            users,
            tags,
        }
    }

    fn itos(value: Option<u64>) -> Option<String> {
        value.map(|v| v.to_string())
    }
}
