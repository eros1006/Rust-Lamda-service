use lambda_runtime::{Context, Error};
use log::{self, error, info};
use wishlist_dto::Wishlist;
use wishlist_dao::wishlist_by_id_from_db;

#[cfg(test)]
mod tests {
    use crate::my_handler;
    use lambda_runtime::Context;

    #[tokio::test]
    async fn get_wishlist_by_id_test() {
        let id = "123456".to_string();
        let wishlist_result = my_handler(id.to_owned(), Context::default()).await;
        let wishlist = wishlist_result.unwrap().to_owned();
        assert_eq!(&wishlist.id, &id);
    }
}

pub async fn my_handler(id: String, c: Context) -> Result<Wishlist, Error> {
    info!("RequestId: {} fetching wishlist by id: {}", c.request_id, id);
    let wishlist_result = wishlist_by_id_from_db(&id).await;
    if wishlist_result.is_err() {
        error!("RequestId: {} Failed to fetch wishlist with id: {}", c.request_id, id);
        error!("RequestId: {} Error {}", c.request_id, wishlist_result.as_ref().err().unwrap());
        return Err(Error::from("Generic, unknown error"));
    }
    if wishlist_result.as_ref().unwrap().is_empty() {
        info!("No wishlist found for id for request {}", c.request_id);
        return Err(Error::from("Element not found"));
    }
    Ok(wishlist_result.as_ref().unwrap().first().unwrap().to_owned())
}