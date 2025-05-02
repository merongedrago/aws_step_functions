use aws_config::{load_defaults, BehaviorVersion};
use aws_sdk_dynamodb::Client;
use lambda_runtime::{service_fn, Error, LambdaEvent};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct GetCountEvent {
    pub count: usize,
    pub msg: String,
}

#[derive(Serialize)]
pub struct GetCountResponse {
    pub count: usize,
    pub message: String,
    pub status: String,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    lambda_runtime::run(service_fn(handler)).await?;
    Ok(())
}

async fn handler(event: LambdaEvent<GetCountEvent>) -> Result<GetCountResponse, Error> {
    let input = event.payload;

    // Log the number of factors
    println!(
        "This is the number of factors that this number has: {}",
        input.count
    );

    Ok(GetCountResponse {
        count: input.count,
        message: input.msg,
        status: "Count received and printed successfully".to_string(),
    })
}
