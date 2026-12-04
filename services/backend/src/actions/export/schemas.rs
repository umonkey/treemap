use crate::domain::export::models::ExportFile;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ExportFileList {
    pub files: Vec<ExportFile>,
}
