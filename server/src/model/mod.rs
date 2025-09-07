#![allow(unused_imports)]

mod db;
mod todo;

pub use db::{DB, init_db};
pub use todo::{Todo, TodoMac, TodoPatch, TodoStatus};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Entity Not Found - {0}[{1}] ")]
    EntityNotFound(&'static str, String),

    #[error(transparent)]
    SqlxError(#[from] sqlx::Error),

    #[error(transparent)]
    IOError(#[from] std::io::Error),
}
