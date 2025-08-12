use simplelog::{SimpleLogger, LevelFilter, Config};

use lambda_runtime::{service_fn, Error};
use uploaded_files_by_brand_and_asset_id::my_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    SimpleLogger::init(
        LevelFilter::Info, Config::default()
    ).unwrap();
    let func = service_fn(my_handler);
    lambda_runtime::run(func).await?;
    Ok(())
}