use lambda_runtime::{run, service_fn, tracing, Error, LambdaEvent};
use serde::{Deserialize, Serialize};

// Input structure (supports both 'factors' and 'error' forms)
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Request {
    Valid { factors: Vec<u32> },
    Error { error: String },
}

// Output structure
#[derive(Debug, Serialize)]
struct Response {
    count: usize,
    msg: String,
}

// Function handler
async fn function_handler(event: LambdaEvent<Request>) -> Result<Response, Error> {
    match event.payload {
        Request::Valid { factors } => {
            let count = factors.len();
            let resp = Response {
                count,
                msg: format!("Received list with {} elements.", count),
            };
            Ok(resp)
        }
        Request::Error { error } => {
            let resp = Response {
                count: 0,
                msg: format!("Error received in payload: {}", error),
            };
            Ok(resp)
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing::init_default_subscriber();
    run(service_fn(function_handler)).await
}
