use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct UserCreate {
    pub email: String,
    pub name: Option<String>,
    pub role: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UserUpdate {
    pub name: Option<String>,
    pub picture: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_update_deserializes_partial_and_full_payloads() {
        let name_only: UserUpdate =
            serde_json::from_str(r#"{"name":"Alice"}"#).expect("name-only payload should parse");
        assert_eq!(name_only.name.as_deref(), Some("Alice"));
        assert_eq!(name_only.picture, None);

        let picture_only: UserUpdate =
            serde_json::from_str(r#"{"picture":"https://example.com/a.png"}"#)
                .expect("picture-only payload should parse");

        assert_eq!(picture_only.name, None);
        assert_eq!(
            picture_only.picture.as_deref(),
            Some("https://example.com/a.png")
        );

        let empty: UserUpdate = serde_json::from_str(r#"{}"#).expect("empty payload should parse");
        assert_eq!(empty.name, None);
        assert_eq!(empty.picture, None);

        let full: UserUpdate =
            serde_json::from_str(r#"{"name":"Bob","picture":"https://example.com/b.png"}"#)
                .expect("full payload should parse");

        assert_eq!(full.name.as_deref(), Some("Bob"));
        assert_eq!(full.picture.as_deref(), Some("https://example.com/b.png"));
    }
}
