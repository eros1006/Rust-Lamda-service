use simple_logger;

use lambda_runtime::{handler_fn, Error};
use wishlist_by_identity_id::my_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    simple_logger::init_with_level(log::Level::Info)?;
    let func = handler_fn(my_handler);
    lambda_runtime::run(func).await?;
    Ok(())
}

