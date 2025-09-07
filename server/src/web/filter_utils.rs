use crate::model::DB;
use std::{convert::Infallible, sync::Arc};
use warp::Filter;

pub fn with_db(db: Arc<DB>) -> impl Filter<Extract = (Arc<DB>,), Error = Infallible> + Clone {
    // any - any request
    // create a Arc copy for each request
    warp::any().map(move || db.clone())
}
