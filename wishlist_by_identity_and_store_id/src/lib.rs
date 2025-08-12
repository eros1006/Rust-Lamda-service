use lambda_runtime::{Context, Error};
use log::{self, error, info};
use wishlist_dto::Wishlist;
use wishlist_dao::wishlist_by_identity_and_store_id_from_db;
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests {
    use crate::{my_handler, WishlistRequest};
    use lambda_runtime::Context;

    #[tokio::test]
    async fn get_wishlist_by_identity_and_store_id_test() {
        let identity_id = "integration_test".to_string();
        let store_id = "a2205d4b-eb8c-47f2-bf56-e30d716720e1".to_string();
        let request = WishlistRequest {
            identity_id: (&identity_id).parse().unwrap(),
            store_id,
        };
        let wishlist_result = my_handler(request, Context::default()).await;
        let wishlist = wishlist_result.unwrap().to_owned();
        assert_eq!(&wishlist.identity_id, &identity_id);
    }

    #[tokio::test]
    async fn get_wishlist_by_identity_and_non_existing_store_id_test() {
        let identity_id = "integration_test".to_string();
        let store_id = "12345656".to_string();
        let request = WishlistRequest {
            identity_id: (&identity_id).parse().unwrap(),
            store_id,
        };
        let wishlist_result = my_handler(request, Context::default()).await;
        assert_eq!(&wishlist_result.is_err(), &true);
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WishlistRequest {
    #[serde(rename = "identityId")]
    pub identity_id: String,
    #[serde(rename = "storeId")]
    pub store_id: String,
}

pub async fn my_handler(request: WishlistRequest, c: Context) -> Result<Wishlist, Error> {
    info!("RequestId: {} fetching wishlist by identity_id: {} and store_id: {}", c.request_id, request.identity_id, request.store_id);
    let wishlists_result = wishlist_by_identity_and_store_id_from_db(&request.identity_id, &request.store_id).await;
    if wishlists_result.is_err() {
        error!("RequestId: {} Failed to fetch wishlist by identity and store id", c.request_id);
        error!("RequestId: {} Error {}", c.request_id, wishlists_result.as_ref().err().unwrap());
        return Err(Error::from("Generic, unknown error"));
    }
    if wishlists_result.as_ref().unwrap().is_empty() {
        info!("RequestId: {} no wishlist found for identityId and storeId", c.request_id);
        return Err(Error::from("Element not found"));
    }
    Ok(wishlists_result.as_ref().unwrap().first().unwrap().to_owned())
}