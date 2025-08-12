use simplelog::{SimpleLogger, LevelFilter, Config};

use lambda_runtime::{service_fn, Error};
use transfer_account_ownership::my_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    SimpleLogger::init(
        LevelFilter::Info, Config::default()
    ).unwrap();
    let func = service_fn(my_handler);
    lambda_runtime::run(func).await?;
    Ok(())
}