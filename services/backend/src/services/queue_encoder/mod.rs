use crate::services::queue_consumer::*;
use crate::types::*;
use log::error;

impl QueueCommand {
    pub fn decode(json: &str) -> Result<Option<Self>> {
        let value: serde_json::Value = serde_json::from_str(json).map_err(|e| {
            error!("Error parsing message: {e}, payload={json}");
            Error::Queue
        })?;

        let command = value["command"]
            .as_str()
            .ok_or("missing command")
            .map_err(|e| {
                error!("Error extracting message command: {e}, payload={json}");
                Error::Queue
            })?;

        let params = value["params"]
            .as_object()
            .ok_or("missing params")
            .map_err(|e| {
                error!("Error extracting message params: {e}, payload={json}");
                Error::Queue
            })?;

        match command {
            "ProcessFile" => {
                let id = params["id"].as_u64().ok_or("missing id").map_err(|e| {
                    error!("Error extracting file id: {e}, payload={json}");
                    Error::Queue
                })?;

                Ok(Some(QueueCommand::ProcessFile(ProcessFileMessage { id })))
            }

            "UpdateTreeAddress" => {
                let id = params["id"].as_u64().ok_or("missing id").map_err(|e| {
                    error!("Error extracting tree id: {e}, payload={json}");
                    Error::Queue
                })?;

                Ok(Some(QueueCommand::UpdateTreeAddress(
                    UpdateTreeAddressMessage { id },
                )))
            }

            "AddPhoto" => {
                let tree_id = params["tree_id"]
                    .as_u64()
                    .ok_or("missing tree_id")
                    .map_err(|e| {
                        error!("Error extracting tree id: {e}, payload={json}");
                        Error::Queue
                    })?;

                let file_id = params["file_id"]
                    .as_u64()
                    .ok_or("missing file_id")
                    .map_err(|e| {
                        error!("Error extracting file id: {e}, payload={json}");
                        Error::Queue
                    })?;

                Ok(Some(QueueCommand::AddPhoto(AddPhotoMessage {
                    tree_id,
                    file_id,
                })))
            }

            "UpdateUserpic" => {
                let user_id = params["user_id"]
                    .as_u64()
                    .ok_or("missing user_id")
                    .map_err(|e| {
                        error!("Error extracting user id: {e}, payload={json}");
                        Error::Queue
                    })?;

                let file_id = params["file_id"]
                    .as_u64()
                    .ok_or("missing file_id")
                    .map_err(|e| {
                        error!("Error extracting file id: {e}, payload={json}");
                        Error::Queue
                    })?;

                Ok(Some(QueueCommand::UpdateUserpic(UpdateUserpicMessage {
                    user_id,
                    file_id,
                })))
            }

            "UpdatePanoramaStats" => {
                let id = params["id"].as_u64().ok_or("missing id").map_err(|e| {
                    error!("Error extracting panorama id: {e}, payload={json}");
                    Error::Queue
                })?;

                Ok(Some(QueueCommand::UpdatePanoramaStats(
                    UpdatePanoramaStatsMessage { id },
                )))
            }

            "DownloadPanoramaLogs" => {
                let id = params["id"].as_u64().ok_or("missing id").map_err(|e| {
                    error!("Error extracting panorama id: {e}, payload={json}");
                    Error::Queue
                })?;

                let log_stream = params["log_stream"]
                    .as_str()
                    .ok_or("missing log_stream")
                    .map_err(|e| {
                        error!("Error extracting log stream: {e}, payload={json}");
                        Error::Queue
                    })?
                    .to_string();

                Ok(Some(QueueCommand::DownloadPanoramaLogs(
                    DownloadPanoramaLogsMessage { id, log_stream },
                )))
            }

            "TagImage" => {
                let id = params["id"].as_u64().ok_or("missing id").map_err(|e| {
                    error!("Error extracting file id: {e}, payload={json}");
                    Error::Queue
                })?;

                Ok(Some(QueueCommand::TagImage(TagImageMessage { id })))
            }

            "UpdateTreeThumbnail" => {
                let id = params["id"].as_u64().ok_or("missing id").map_err(|e| {
                    error!("Error extracting tree id: {e}, payload={json}");
                    Error::Queue
                })?;

                Ok(Some(QueueCommand::UpdateTreeThumbnail(
                    UpdateTreeThumbnailMessage { id },
                )))
            }

            _ => {
                error!("Could not parse message: {json}");
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
#[allow(unreachable_patterns)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_process_file() {
        let json = r#"{"command":"ProcessFile","params":{"id":12345}}"#;

        let command = QueueCommand::decode(json)
            .expect("Error parsing command.")
            .expect("No command found.");

        match command {
            QueueCommand::ProcessFile(message) => {
                assert_eq!(message.id, 12345);
            }

            _ => panic!("Expected ProcessFile, got {command:?}"),
        }
    }

    #[test]
    fn test_encode_process_file() {
        let message = ProcessFileMessage { id: 12345 };

        assert_eq!(
            message.encode(),
            r#"{"command":"ProcessFile","params":{"id":12345}}"#
        );
    }

    #[test]
    fn test_decode_update_panorama_stats() {
        let json = r#"{"command":"UpdatePanoramaStats","params":{"id":12345}}"#;

        let command = QueueCommand::decode(json)
            .expect("Error parsing command.")
            .expect("No command found.");

        match command {
            QueueCommand::UpdatePanoramaStats(message) => {
                assert_eq!(message.id, 12345);
            }

            _ => panic!("Expected UpdatePanoramaStats, got {command:?}"),
        }
    }

    #[test]
    fn test_encode_update_panorama_stats() {
        let message = UpdatePanoramaStatsMessage { id: 12345 };

        assert_eq!(
            message.encode(),
            r#"{"command":"UpdatePanoramaStats","params":{"id":12345}}"#
        );
    }

    #[test]
    fn test_decode_download_panorama_logs() {
        let json =
            r#"{"command":"DownloadPanoramaLogs","params":{"id":12345,"log_stream":"extract-1"}}"#;

        let command = QueueCommand::decode(json)
            .expect("Error parsing command.")
            .expect("No command found.");

        match command {
            QueueCommand::DownloadPanoramaLogs(message) => {
                assert_eq!(message.id, 12345);
                assert_eq!(message.log_stream, "extract-1");
            }

            _ => panic!("Expected DownloadPanoramaLogs, got {command:?}"),
        }
    }

    #[test]
    fn test_encode_download_panorama_logs() {
        let message = DownloadPanoramaLogsMessage {
            id: 12345,
            log_stream: "extract-1".to_string(),
        };

        assert_eq!(
            message.encode(),
            r#"{"command":"DownloadPanoramaLogs","params":{"id":12345,"log_stream":"extract-1"}}"#
        );
    }

    #[test]
    fn test_decode_tag_image() {
        let json = r#"{"command":"TagImage","params":{"id":12345}}"#;

        let command = QueueCommand::decode(json)
            .expect("Error parsing command.")
            .expect("No command found.");

        match command {
            QueueCommand::TagImage(message) => {
                assert_eq!(message.id, 12345);
            }

            _ => panic!("Expected TagImage, got {command:?}"),
        }
    }

    #[test]
    fn test_encode_tag_image() {
        let message = TagImageMessage { id: 12345 };

        assert_eq!(
            message.encode(),
            r#"{"command":"TagImage","params":{"id":12345}}"#
        );
    }

    #[test]
    fn test_decode_update_tree_thumbnail() {
        let json = r#"{"command":"UpdateTreeThumbnail","params":{"id":12345}}"#;

        let command = QueueCommand::decode(json)
            .expect("Error parsing command.")
            .expect("No command found.");

        match command {
            QueueCommand::UpdateTreeThumbnail(message) => {
                assert_eq!(message.id, 12345);
            }

            _ => panic!("Expected UpdateTreeThumbnail, got {command:?}"),
        }
    }

    #[test]
    fn test_encode_update_tree_thumbnail() {
        let message = UpdateTreeThumbnailMessage { id: 12345 };

        assert_eq!(
            message.encode(),
            r#"{"command":"UpdateTreeThumbnail","params":{"id":12345}}"#
        );
    }

    #[test]
    fn test_every_command_decodes() {
        let messages = [
            (ProcessFileMessage { id: 12345 }.encode(), "process_file"),
            (
                UpdateTreeAddressMessage { id: 12345 }.encode(),
                "update_tree_address",
            ),
            (
                AddPhotoMessage {
                    tree_id: 12345,
                    file_id: 67890,
                }
                .encode(),
                "add_photo",
            ),
            (
                UpdateUserpicMessage {
                    user_id: 12345,
                    file_id: 67890,
                }
                .encode(),
                "update_userpic",
            ),
            (
                UpdatePanoramaStatsMessage { id: 12345 }.encode(),
                "update_panorama_stats",
            ),
            (
                DownloadPanoramaLogsMessage {
                    id: 12345,
                    log_stream: "extract-1".to_string(),
                }
                .encode(),
                "download_panorama_logs",
            ),
            (TagImageMessage { id: 12345 }.encode(), "tag_image"),
            (
                UpdateTreeThumbnailMessage { id: 12345 }.encode(),
                "update_tree_thumbnail",
            ),
        ];

        for (json, expected_name) in messages {
            let command = QueueCommand::decode(&json).expect("Error parsing command.");

            let command = command.unwrap_or_else(|| panic!("Missing decoder for message: {json}"));

            assert_eq!(
                command.name(),
                expected_name,
                "Unexpected name for message: {json}"
            );
        }
    }

    #[test]
    fn test_command_names_are_distinct() {
        let names = [
            ProcessFileMessage { id: 1 }.encode(),
            UpdateTreeAddressMessage { id: 1 }.encode(),
            AddPhotoMessage {
                tree_id: 1,
                file_id: 2,
            }
            .encode(),
            UpdateUserpicMessage {
                user_id: 1,
                file_id: 2,
            }
            .encode(),
            UpdatePanoramaStatsMessage { id: 1 }.encode(),
            DownloadPanoramaLogsMessage {
                id: 1,
                log_stream: "extract-1".to_string(),
            }
            .encode(),
            TagImageMessage { id: 1 }.encode(),
            UpdateTreeThumbnailMessage { id: 1 }.encode(),
        ];

        let mut distinct = std::collections::HashSet::new();

        for json in names {
            let command = QueueCommand::decode(&json)
                .expect("Error parsing command.")
                .expect("Missing decoder for message.");

            assert!(
                distinct.insert(command.name()),
                "Duplicate command name: {}",
                command.name()
            );
        }
    }
}
