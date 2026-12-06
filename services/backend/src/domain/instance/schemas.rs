use super::models::Instance;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Deserialize)]
pub struct InstanceUpdate {
    pub name: Option<String>,
    pub description: Option<String>,
    pub is_private: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct InstanceRead {
    pub name: String,
    pub description: Option<String>,
    pub is_private: bool,
}

impl From<Instance> for InstanceRead {
    fn from(instance: Instance) -> Self {
        Self {
            name: instance.name,
            description: instance.description,
            is_private: instance.is_private,
        }
    }
}
