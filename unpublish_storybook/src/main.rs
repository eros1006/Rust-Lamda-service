use simplelog::{SimpleLogger, LevelFilter, Config};

use lambda_runtime::{Error, handler_fn};
use unpublish_storybook::my_handler;

#[tokio::main]
async fn main() -> Result<(), Error> {
    SimpleLogger::init(
        LevelFilter::Info, Config::default()
    ).unwrap();
    let func = handler_fn(my_handler);
    lambda_runtime::run(func).await?;
    Ok(())
}