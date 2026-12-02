use super::schemas::HistoryList;
use crate::domain::journal::JournalChange;
use crate::domain::user::UserRepository;
use crate::services::{Context, Injectable};
use crate::types::Result;
use std::collections::HashSet;
use std::sync::Arc;

pub struct HistoryLoader {
    users: Arc<UserRepository>,
}

impl HistoryLoader {
    pub async fn load_list(&self, changes: &[JournalChange]) -> Result<HistoryList> {
        let mut seen = HashSet::new();
        let user_ids: Vec<u64> = changes
            .iter()
            .map(|change| change.actor_id)
            .filter(|id| seen.insert(*id))
            .collect();

        let users = self.users.get_multiple(&user_ids).await?;

        Ok(HistoryList::from_changes(changes, &users))
    }
}

impl Injectable for HistoryLoader {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            users: Arc::new(ctx.build::<UserRepository>()?),
        })
    }
}
