use crate::domain::file::FileRepository;
use crate::domain::media::{MediaEntity, MediaRepository};
use crate::domain::observation::ObservationRepository;
use crate::domain::tag::{TagRepository, ENTITY_TYPE_TREE};
use crate::domain::tree::TreeRepository;
use crate::domain::water::WaterRepository;
use crate::infra::database::Database;
use crate::infra::export::ExportClient;
use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::services::*;
use crate::types::Result;
use chrono::Local;
use std::collections::{HashMap, HashSet};
use std::io::Read;

async fn get_public_instance_ids(db: &Database) -> Result<HashSet<u64>> {
    let rows = db
        .fetch_sql("SELECT id FROM instances WHERE is_private = 0", &[])
        .await?;

    let mut ids = HashSet::new();

    for row in rows {
        ids.insert(row.require_u64("id")?);
    }

    Ok(ids)
}

pub async fn export_database_command() -> Result<()> {
    let state = AppState::new().await?.session().await?;

    let trees = state.build::<TreeRepository>()?;

    let tags = state.build::<TagRepository>()?;

    let media = state.build::<MediaRepository>()?;

    let files = state.build::<FileRepository>()?;

    let observations = state.build::<ObservationRepository>()?;

    let water = state.build::<WaterRepository>()?;

    let client = ExportClient::new().await?;

    let osm_ids: HashMap<u64, u64> = tags
        .find_by_key(ENTITY_TYPE_TREE, "osm:id")
        .await?
        .iter()
        .filter_map(|tag| {
            tag.value
                .parse::<u64>()
                .ok()
                .map(|osm_id| (tag.entity_id, osm_id))
        })
        .collect();

    let public_instance_ids = get_public_instance_ids(&state.database()).await?;

    let trees: Vec<_> = trees
        .all()
        .await?
        .into_iter()
        .filter(|tree| public_instance_ids.contains(&tree.instance_id))
        .collect();
    let exported_tree_ids: HashSet<u64> = trees.iter().map(|tree| tree.id).collect();
    println!("Exported {} trees.", trees.len());

    for tree in &trees {
        client
            .add_tree(tree, osm_ids.get(&tree.id).copied())
            .await?;
    }

    let links: Vec<_> = media
        .find_all_by_entity_type(MediaEntity::Tree)
        .await?
        .into_iter()
        .filter(|link| exported_tree_ids.contains(&link.entity_id))
        .collect();
    let files_base_url = get_secret_or(EnvVar::FilesBaseUrl, "https://treemap.am/files/");
    let mut exported_files = 0;

    for link in &links {
        if link.is_deleted() {
            continue;
        }

        let Some(details) = files.get_details(link.file_id).await? else {
            continue;
        };

        if !details.is_listable() || details.small().or_else(|| details.original()).is_none() {
            continue;
        }

        client.add_file(link, &details, &files_base_url).await?;

        exported_files += 1;
    }

    println!("Exported {exported_files} tree files.");

    let observations: Vec<_> = observations
        .all()
        .await?
        .into_iter()
        .filter(|obs| exported_tree_ids.contains(&obs.tree_id))
        .collect();
    println!("Exported {} observations.", observations.len());

    for observation in &observations {
        client.add_observation(observation).await?;
    }

    let water: Vec<_> = water
        .all()
        .await?
        .into_iter()
        .filter(|source| public_instance_ids.contains(&source.instance_id))
        .collect();
    println!("Exported {} water sources.", water.len());

    for source in &water {
        client.add_water(source).await?;
    }

    let zipped = client.finalize().await?;

    let mut data = Vec::new();
    std::fs::File::open(zipped.path())?.read_to_end(&mut data)?;

    let path = format!("export/{}.sqlite.gz", Local::now().format("%Y-%m-%d"));

    state.backups.write_file(&path, &data, false).await?;

    println!("Database export uploaded as {}", path);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infra::database::Value;

    #[tokio::test]
    async fn test_get_public_instance_ids_excludes_private_instances() {
        let state = AppState::new()
            .await
            .expect("Error creating app state.")
            .session()
            .await
            .expect("Error creating session state.");

        let db = state.database();

        db.execute_sql(
            "INSERT INTO instances (id, domain, name, description, email, enabled, is_private) VALUES (?, ?, ?, ?, ?, 1, 0)",
            &[
                Value::from(101_i64),
                Value::from("public-export.example.com".to_string()),
                Value::from("Public".to_string()),
                Value::from("Public instance".to_string()),
                Value::from("public@example.com".to_string()),
            ],
        )
        .await
        .expect("Failed to insert public instance");

        db.execute_sql(
            "INSERT INTO instances (id, domain, name, description, email, enabled, is_private) VALUES (?, ?, ?, ?, ?, 1, 1)",
            &[
                Value::from(102_i64),
                Value::from("private-export.example.com".to_string()),
                Value::from("Private".to_string()),
                Value::from("Private instance".to_string()),
                Value::from("private@example.com".to_string()),
            ],
        )
        .await
        .expect("Failed to insert private instance");

        let ids = get_public_instance_ids(&db)
            .await
            .expect("Should query public instances");

        assert!(ids.contains(&101));
        assert!(!ids.contains(&102));
    }
}
