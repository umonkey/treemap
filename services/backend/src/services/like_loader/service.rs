use super::schemas::*;
use crate::domain::like::{Like, LikeEntity};
use crate::domain::tree::TreeRepository;
use crate::domain::user::{User, UserRepository};
use crate::services::*;
use crate::types::*;
use crate::utils::unique_ids;
use std::sync::Arc;

pub struct LikeLoader {
    trees: Arc<TreeRepository>,
    users: Arc<UserRepository>,
}

impl LikeLoader {
    pub async fn load_list(&self, likes: &[Like]) -> Result<LikeList> {
        let tree_ids: Vec<u64> = likes
            .iter()
            .filter(|r| r.entity_type == LikeEntity::Tree)
            .map(|r| r.entity_id)
            .collect();
        let trees = self.trees.get_multiple(&tree_ids).await?;

        let mut user_ids: Vec<u64> = trees.iter().map(|t| t.added_by).collect();
        user_ids.extend(
            likes
                .iter()
                .filter(|r| r.entity_type == LikeEntity::User)
                .map(|r| r.entity_id),
        );
        let users = self.load_users(&user_ids).await?;

        Ok(LikeList::from_records(likes, &users, &trees))
    }

    async fn load_users(&self, user_ids: &[u64]) -> Result<Vec<User>> {
        let ids = unique_ids(user_ids);
        let users = self.users.get_multiple(&ids).await?;
        Ok(users)
    }
}

impl Injectable for LikeLoader {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            trees: Arc::new(ctx.build::<TreeRepository>()?),
            users: Arc::new(ctx.build::<UserRepository>()?),
        })
    }
}
