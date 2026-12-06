use super::schemas::ExportFileList;
use crate::domain::export::ExportService;
use crate::services::app::{CurrentInstance, RequireAccess, TreeRead};
use crate::services::Injected;
use crate::types::*;
use actix_web::{get, web::Json};

#[get("/files")]
pub async fn get_export_files_action(
    _access: RequireAccess<TreeRead>,
    instance: CurrentInstance,
    service: Injected<ExportService>,
) -> Result<Json<ExportFileList>> {
    let files = service.list_recent(instance.id, 10).await?;
    Ok(Json(ExportFileList { files }))
}
