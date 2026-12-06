use serde::Serialize;

use crate::domain::file::{file_url, File, FileDetails};

#[derive(Debug, Serialize)]
pub struct FileStatusResponse {
    pub ready: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct FileUrls {
    pub original: Option<String>,
    pub large: Option<String>,
    pub small: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FileRead {
    pub id: String,
    pub added_at: u64,
    pub added_by: String,
    pub urls: FileUrls,
    pub kind: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub ai_category: Option<String>,
}

impl From<File> for FileStatusResponse {
    fn from(file: File) -> Self {
        Self {
            ready: file.status == crate::domain::file::FileStatus::Ready,
        }
    }
}

impl FileRead {
    pub fn from_file_details(details: &FileDetails, base_url: &str) -> Self {
        let file = &details.file;

        let url = |name: &str| {
            details
                .variant(name)
                .map(|variant| file_url(base_url, &variant.key))
        };

        Self {
            id: file.id.to_string(),
            added_at: file.created_at,
            added_by: file.created_by.to_string(),
            urls: FileUrls {
                original: url("original"),
                large: url("large"),
                small: url("small"),
            },
            kind: file.kind.as_str().to_string(),
            width: details.width(),
            height: details.height(),
            ai_category: file.ai_category.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::file::File;

    #[test]
    fn from_file_details_maps_ai_category() {
        let mut details = FileDetails {
            file: File {
                id: 42,
                created_at: 100,
                created_by: 7,
                ai_category: Some("whole_tree".to_string()),
                ..Default::default()
            },
            variants: Vec::new(),
        };

        let read = FileRead::from_file_details(&details, "https://example.com/files/");
        assert_eq!(read.ai_category.as_deref(), Some("whole_tree"));

        let json = serde_json::to_value(&read).expect("serialize FileRead");
        assert_eq!(json["ai_category"], "whole_tree");

        details.file.ai_category = None;
        let read_none = FileRead::from_file_details(&details, "https://example.com/files/");
        assert_eq!(read_none.ai_category, None);

        let json_none = serde_json::to_value(&read_none).expect("serialize FileRead");
        assert!(json_none["ai_category"].is_null());
    }
}
