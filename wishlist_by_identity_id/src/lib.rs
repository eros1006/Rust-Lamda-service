use lambda_runtime::{Context, Error};
use log::{self, error, info};
use wishlist_dto::Wishlist;
use wishlist_dao::wishlist_by_identity_id_from_db;

#[cfg(test)]
mod tests {
    use crate::my_handler;
    use lambda_runtime::Context;

    #[tokio::test]
    async fn get_wishlist_by_id_test() {
        let identity_id = "userxyz".to_string();
        let wishlist_result = my_handler(identity_id.to_owned(), Context::default()).await;
        let wishlist = wishlist_result.unwrap().to_owned();
        assert_eq!(&wishlist.identity_id, &identity_id);
    }
}

pub async fn my_handler(identity_id: String, c: Context) -> Result<Wishlist, Error> {
    let decoded_identity_id = identity_id.replace("%3A", ":");
    info!("RequestId: {} fetching wishlist by identity_id: {}", c.request_id, decoded_identity_id);
    let wishlist_result = wishlist_by_identity_id_from_db(&decoded_identity_id).await;
    if wishlist_result.is_err() {
        error!("RequestId: {} Failed to fetch wishlist by identity_id", c.request_id);
        error!("RequestId: {} Error {}", c.request_id, wishlist_result.as_ref().err().unwrap());
        return Err(Error::from("Generic, unknown error"));
    }
    if wishlist_result.as_ref().unwrap().is_empty() {
        info!("RequestId: {} no wishlist found for identityId", c.request_id);
        return Err(Error::from("Element not found"));
    }
    Ok(wishlist_result.as_ref().unwrap().first().unwrap().to_owned())
}