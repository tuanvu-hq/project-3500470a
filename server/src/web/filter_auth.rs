use super::filter_utils::with_db;
use crate::model::DB;
use crate::security::{UserCtx, utx_from_token};
use crate::web::Error;
use std::sync::Arc;
use warp::{Filter, Rejection};

const HEADER_XAUTH: &str = "X-Auth-Token";

pub fn do_auth(db: Arc<DB>) -> impl Filter<Extract = (UserCtx,), Error = Rejection> + Clone {
    // any - any request
    // with_db(db) - with Arc reference
    // optional(HEADER_XAUTH) - optional X-Auth-Token
    warp::any()
        .and(with_db(db))
        .and(warp::header::optional(HEADER_XAUTH))
        .and_then(|db: Arc<DB>, xauth: Option<String>| async move {
            match xauth {
                Some(xauth) => {
                    let utx = utx_from_token(&db, &xauth).await?;

                    Ok::<UserCtx, Rejection>(utx)
                }
                // _ => {
                //     let utx = utx_from_token(&db, "123").await?;

                //     Ok::<UserCtx, Rejection>(utx)
                // }
                None => Err(Error::FailAuthMissingXAuth.into()),
            }
        })
}
