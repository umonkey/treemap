use super::schemas::*;
use crate::actions::file::FileRead;
use crate::domain::file::{file_url, FileRepository};
use crate::domain::tag::{TagRepository, ENTITY_TYPE_TREE};
use crate::domain::tree::Tree;
use crate::domain::tree_file::TreeFileRepository;
use crate::domain::user::{User, UserRepository};
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::services::*;
use crate::types::Result;
use crate::utils::unique_ids;
use log::debug;
use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::Arc;

pub struct TreeLoader {
    users: Arc<UserRepository>,
    files: Arc<FileRepository>,
    tree_files: Arc<TreeFileRepository>,
    tags: Arc<TagRepository>,
}

impl TreeLoader {
    pub async fn load_list(&self, trees: &[Tree]) -> Result<TreeList> {
        debug!("Enriching a list of {} trees.", trees.len());

        let user_ids: Vec<u64> = trees.iter().map(|t| t.added_by).collect();
        let users = self.load_users(&user_ids).await?;

        debug!("Found {} users.", users.len());

        let mut res = TreeList::from_trees(trees).with_users(&users);

        let base_url = self.base_url();

        for (read, tree) in res.trees.iter_mut().zip(trees.iter()) {
            read.thumbnail_url = thumbnail_url(&base_url, tree.thumbnail_file_id);
        }

        debug!("Finished building the list.");

        Ok(res)
    }

    pub async fn load_single(&self, tree: &Tree) -> Result<SingleTreeResponse> {
        let mut files = self.find_files(tree.id).await?;

        sort_tree_files(&mut files);

        let user_ids = self.collect_user_ids(tree, &files).await?;
        let users = self.users.get_multiple(&user_ids).await?;
        let tags = self.tags.find_by_entity(ENTITY_TYPE_TREE, tree.id).await?;

        let mut response = SingleTreeResponse::from_tree(tree, &files, &users, &tags);
        response.thumbnail_url = thumbnail_url(&self.base_url(), tree.thumbnail_file_id);

        Ok(response)
    }

    async fn load_users(&self, user_ids: &[u64]) -> Result<Vec<User>> {
        let ids = unique_ids(user_ids);
        let users = self.users.get_multiple(&ids).await?;
        Ok(users)
    }

    async fn collect_user_ids(&self, tree: &Tree, files: &[FileRead]) -> Result<Vec<u64>> {
        let mut user_ids = Vec::new();

        user_ids.push(tree.added_by);

        for file in files {
            if let Ok(user_id) = file.added_by.parse::<u64>() {
                user_ids.push(user_id);
            }
        }

        Ok(user_ids)
    }

    async fn find_files(&self, tree_id: u64) -> Result<Vec<FileRead>> {
        let base_url = self.base_url();
        let mut files = Vec::new();
        let mut seen = HashSet::new();

        for link in self.tree_files.find_by_tree(tree_id).await? {
            if link.is_deleted() {
                continue;
            }

            if !seen.insert(link.file_id) {
                continue;
            }

            if let Some(details) = self.files.get_details(link.file_id).await? {
                if details.is_listable() {
                    files.push(FileRead::from_file_details(&details, &base_url));
                }
            }
        }

        Ok(files)
    }

    fn base_url(&self) -> String {
        get_secret_or(EnvVar::FilesBaseUrl, "https://treemap.am/files/")
    }
}

impl Injectable for TreeLoader {
    fn inject(ctx: &dyn Context) -> Result<Self> {
        Ok(Self {
            users: Arc::new(ctx.build::<UserRepository>()?),
            files: Arc::new(ctx.build::<FileRepository>()?),
            tree_files: Arc::new(ctx.build::<TreeFileRepository>()?),
            tags: Arc::new(ctx.build::<TagRepository>()?),
        })
    }
}

fn thumbnail_url(base_url: &str, thumbnail_file_id: Option<u64>) -> Option<String> {
    thumbnail_file_id.map(|id| file_url(base_url, &format!("files/{id}/small.jpg")))
}

fn category_rank(category: Option<&str>) -> u8 {
    match category {
        Some("whole_tree") => 0,
        Some("leaf") => 1,
        Some("fruit") => 2,
        Some("damage") => 3,
        _ => 4,
    }
}

fn sort_tree_files(files: &mut [FileRead]) {
    files.sort_by(|a, b| {
        (
            category_rank(a.ai_category.as_deref()),
            Reverse(a.added_at),
            Reverse(a.id.parse::<u64>().unwrap_or(0)),
        )
            .cmp(&(
                category_rank(b.ai_category.as_deref()),
                Reverse(b.added_at),
                Reverse(b.id.parse::<u64>().unwrap_or(0)),
            ))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::file::{File, FileDetails};

    fn make_file(id: u64, added_at: u64, ai_category: Option<&str>) -> FileRead {
        let details = FileDetails {
            file: File {
                id,
                created_at: added_at,
                created_by: 1,
                ai_category: ai_category.map(str::to_string),
                ..Default::default()
            },
            variants: Vec::new(),
        };

        FileRead::from_file_details(&details, "")
    }

    #[test]
    fn sort_tree_files_orders_by_category_then_added_at_desc_then_id_desc() {
        let mut files = vec![
            make_file(1, 500, None),
            make_file(2, 400, Some("bark")),
            make_file(3, 100, Some("damage")),
            make_file(4, 200, Some("fruit")),
            make_file(5, 300, Some("leaf")),
            make_file(6, 150, Some("whole_tree")),
            make_file(7, 250, Some("whole_tree")),
            make_file(8, 250, Some("whole_tree")),
            make_file(10, 400, Some("irrelevant")),
        ];

        sort_tree_files(&mut files);

        let ids: Vec<&str> = files.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, vec!["8", "7", "6", "5", "4", "3", "1", "10", "2"]);
    }
}
