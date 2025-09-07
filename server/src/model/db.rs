use sqlx::{Error, Pool, Postgres, postgres::PgPoolOptions};
use std::{fs, path::PathBuf, time::Duration};

pub type DB = Pool<Postgres>;

const PG_HOST: &str = "localhost";
const PG_ROOT_DB: &str = "postgres";
const PG_ROOT_USER: &str = "postgres";
const PG_ROOT_PWD: &str = "postgres";

const PG_TODO_DB: &str = "todo_app";
const PG_TODO_USER: &str = "todo_user";
const PG_TODO_PWD: &str = "todo_password";
const PG_TODO_MAX_CON: u32 = 5;

const SQL_DIR: &str = "sql/";
const SQL_RECREATE: &str = "sql/00-recreate-db.sql";

pub async fn init_db() -> Result<DB, Error> {
    {
        let root_db = new_db_pool(PG_HOST, PG_ROOT_DB, PG_ROOT_USER, PG_ROOT_PWD, 1).await?;

        pexec(&root_db, SQL_RECREATE).await?;
    }

    let todo_db = new_db_pool(PG_HOST, PG_TODO_DB, PG_TODO_USER, PG_TODO_PWD, 1).await?;
    let mut paths: Vec<PathBuf> = fs::read_dir(SQL_DIR)?
        .into_iter()
        .filter_map(|item| item.ok().map(|item| item.path()))
        .collect();

    paths.sort();

    for path in paths {
        if let Some(path) = path.to_str() {
            if path.ends_with(".sql") && path != SQL_RECREATE {
                pexec(&todo_db, &path).await?;
            }
        }
    }

    new_db_pool(
        PG_HOST,
        PG_TODO_DB,
        PG_TODO_USER,
        PG_TODO_PWD,
        PG_TODO_MAX_CON,
    )
    .await
}

async fn new_db_pool(
    host: &str,
    db: &str,
    user: &str,
    pwd: &str,
    max_con: u32,
) -> Result<DB, Error> {
    let connection = format!("postgres://{}:{}@{}/{}", user, pwd, host, db);

    PgPoolOptions::new()
        .max_connections(max_con)
        .acquire_timeout(Duration::from_millis(500)) // time to find replacement
        .connect(&connection)
        .await
}

async fn pexec(db: &DB, path: &str) -> Result<(), Error> {
    let content = fs::read_to_string(path).map_err(|ex| {
        println!("ERROR reading {} (cause: {:?})", path, ex);
        ex
    })?;

    let queries: Vec<&str> = content.split(";").collect();

    for query in queries {
        match sqlx::query(&query).execute(db).await {
            Ok(_) => (),
            Err(ex) => println!("WARNING - pexec - SQL file '{}' FAILED cause: {}", path, ex),
        }
    }

    Ok(())
}

#[cfg(test)]
#[path = "../_tests/model_db.rs"]
mod tests;
