use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::collection::{
    CollectionSummary, CreateCollectionInput, RenameCollectionInput, SetGameCollectionsInput,
};

pub fn list_collections(conn: &Connection) -> AppResult<Vec<CollectionSummary>> {
    let mut stmt = conn.prepare(
        "SELECT
            c.id,
            c.name,
            c.description,
            c.accent_color,
            COUNT(cg.game_id) AS game_count,
            c.created_at,
            c.updated_at
         FROM collections c
         LEFT JOIN collection_games cg ON cg.collection_id = c.id
         GROUP BY c.id
         ORDER BY c.name COLLATE NOCASE ASC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(CollectionSummary {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            accent_color: row.get(3)?,
            game_count: row.get(4)?,
            created_at: row.get(5)?,
            updated_at: row.get(6)?,
        })
    })?;

    let mut collections = Vec::new();
    for row in rows {
        collections.push(row?);
    }
    Ok(collections)
}

pub fn create_collection(
    conn: &Connection,
    input: &CreateCollectionInput,
) -> AppResult<CollectionSummary> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation(
            "collection name cannot be empty".to_string(),
        ));
    }
    if name.chars().count() > 48 {
        return Err(AppError::Validation(
            "collection name cannot exceed 48 characters".to_string(),
        ));
    }

    let exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM collections WHERE name = ?1 COLLATE NOCASE",
        params![name],
        |row| row.get(0),
    )?;
    if exists > 0 {
        return Err(AppError::Validation(format!(
            "a collection named '{name}' already exists"
        )));
    }

    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let description = input
        .description
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_string();

    conn.execute(
        "INSERT INTO collections (id, name, description, accent_color, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![id, name, description, input.accent_color, now],
    )?;

    get_collection_by_id(conn, &id)
}

pub fn rename_collection(
    conn: &Connection,
    input: &RenameCollectionInput,
) -> AppResult<CollectionSummary> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation(
            "collection name cannot be empty".to_string(),
        ));
    }

    let conflict: i64 = conn.query_row(
        "SELECT COUNT(*) FROM collections WHERE name = ?1 COLLATE NOCASE AND id != ?2",
        params![name, input.id],
        |row| row.get(0),
    )?;
    if conflict > 0 {
        return Err(AppError::Validation(format!(
            "a collection named '{name}' already exists"
        )));
    }

    let now = Utc::now().to_rfc3339();
    let description = input.description.as_deref().unwrap_or("").trim();
    let affected = conn.execute(
        "UPDATE collections SET name = ?1, description = ?2, updated_at = ?3 WHERE id = ?4",
        params![name, description, now, input.id],
    )?;

    if affected == 0 {
        return Err(AppError::NotFound(format!(
            "collection '{}' not found",
            input.id
        )));
    }

    get_collection_by_id(conn, &input.id)
}

pub fn delete_collection(conn: &Connection, id: &str) -> AppResult<()> {
    let affected = conn.execute("DELETE FROM collections WHERE id = ?1", params![id])?;
    if affected == 0 {
        return Err(AppError::NotFound(format!("collection '{id}' not found")));
    }
    Ok(())
}

pub fn set_game_collections(
    conn: &Connection,
    input: &SetGameCollectionsInput,
) -> AppResult<Vec<String>> {
    let game_exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM games WHERE id = ?1",
        params![input.game_id],
        |row| row.get(0),
    )?;
    if game_exists == 0 {
        return Err(AppError::NotFound(format!(
            "game '{}' not found",
            input.game_id
        )));
    }

    let now = Utc::now().to_rfc3339();
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "DELETE FROM collection_games WHERE game_id = ?1",
        params![input.game_id],
    )?;

    for (idx, collection_id) in input.collection_ids.iter().enumerate() {
        tx.execute(
            "INSERT OR IGNORE INTO collection_games (collection_id, game_id, position, added_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![collection_id, input.game_id, idx as i64, now],
        )?;
    }
    tx.commit()?;

    get_game_collection_ids(conn, &input.game_id)
}

pub fn get_game_collection_ids(conn: &Connection, game_id: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT collection_id FROM collection_games WHERE game_id = ?1 ORDER BY position ASC",
    )?;
    let rows = stmt.query_map(params![game_id], |row| row.get(0))?;
    let mut ids = Vec::new();
    for row in rows {
        ids.push(row?);
    }
    Ok(ids)
}

fn get_collection_by_id(conn: &Connection, id: &str) -> AppResult<CollectionSummary> {
    let result = conn.query_row(
        "SELECT
            c.id,
            c.name,
            c.description,
            c.accent_color,
            COUNT(cg.game_id) AS game_count,
            c.created_at,
            c.updated_at
         FROM collections c
         LEFT JOIN collection_games cg ON cg.collection_id = c.id
         WHERE c.id = ?1
         GROUP BY c.id",
        params![id],
        |row| {
            Ok(CollectionSummary {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                accent_color: row.get(3)?,
                game_count: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    );

    match result {
        Ok(item) => Ok(item),
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            Err(AppError::NotFound(format!("collection '{id}' not found")))
        }
        Err(err) => Err(AppError::Database(err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::Database;
    use crate::models::game::NewGameInput;

    #[test]
    fn collections_crud_and_game_assignment_work() {
        let db = Database::open_in_memory().expect("db");

        let created = db
            .with_conn(|conn| {
                create_collection(
                    conn,
                    &CreateCollectionInput {
                        name: "Indie Favorites".to_string(),
                        description: Some("Hand-picked indies".to_string()),
                        accent_color: Some("#00E5FF".to_string()),
                    },
                )
            })
            .expect("create collection");

        assert_eq!(created.name, "Indie Favorites");
        assert_eq!(created.game_count, 0);

        let dup = db
            .with_conn(|conn| {
                create_collection(
                    conn,
                    &CreateCollectionInput {
                        name: "indie favorites".to_string(),
                        description: None,
                        accent_color: None,
                    },
                )
            })
            .expect_err("duplicate name must fail");
        assert_eq!(dup.code(), "VALIDATION_ERROR");

        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Celeste".to_string(),
                        platform: "local".to_string(),
                        platform_app_id: None,
                        executable_path: Some("D:\\Games\\Celeste\\Celeste.exe".to_string()),
                        install_dir: Some("D:\\Games\\Celeste".to_string()),
                        launch_args: None,
                        emulator_profile_id: None,
                        rom_path: None,
                        launch_uri: None,
                        game_size_bytes: None,
                        description: None,
                        developer: Some("Maddy Makes Games".to_string()),
                        publisher: None,
                        release_date: Some("2018-01-25".to_string()),
                        release_year: Some(2018),
                        genres: Some(vec!["Platformer".to_string()]),
                        game_version: None,
                        save_game_dir: None,
                        cover_path: None,
                        banner_path: None,
                        logo_path: None,
                    },
                )
            })
            .expect("insert game");

        let assigned = db
            .with_conn(|conn| {
                set_game_collections(
                    conn,
                    &SetGameCollectionsInput {
                        game_id: game.id.clone(),
                        collection_ids: vec![created.id.clone()],
                    },
                )
            })
            .expect("assign");
        assert_eq!(assigned, vec![created.id.clone()]);

        let all = db.with_conn(list_collections).expect("list");
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].game_count, 1);

        let renamed = db
            .with_conn(|conn| {
                rename_collection(
                    conn,
                    &RenameCollectionInput {
                        id: created.id.clone(),
                        name: "Top Indies".to_string(),
                        description: Some("Updated".to_string()),
                    },
                )
            })
            .expect("rename");
        assert_eq!(renamed.name, "Top Indies");

        db.with_conn(|conn| delete_collection(conn, &created.id))
            .expect("delete");
        let after = db.with_conn(list_collections).expect("list after");
        assert!(after.is_empty());
    }
}
