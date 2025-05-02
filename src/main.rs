use lambda_runtime::{service_fn, Error as LambdaError, LambdaEvent};
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FactorsRequest {
    #[serde(default = "default_number")]
    number: u32,
}

const MAX_NUMBER: u32 = 1_000_000;

fn default_number() -> u32 {
    2
}

#[derive(Debug, thiserror::Error)]
pub enum FactorsError {
    #[error("Number must be 1-{MAX_NUMBER} (got {0})")]
    InvalidNumber(u32),
}

#[derive(Debug, Serialize)]
struct FactorsResponse {
    factors: Option<Vec<u32>>,
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata: Option<ResponseMetadata>,
}

#[derive(Debug, Serialize)]
struct ResponseMetadata {
    #[serde(rename = "executionTimeMs")]
    execution_time_ms: f64,
    #[serde(rename = "throughputFactorsMs")]
    throughput: f64,
    number: u32,
}

impl FactorsResponse {
    fn success(factors: Vec<u32>, number: u32, duration: Duration) -> Self {
        let execution_time_ms = duration.as_secs_f64() * 1000.0;
        let throughput = factors.len() as f64 / execution_time_ms;

        Self {
            factors: Some(factors),
            error: None,
            metadata: Some(ResponseMetadata {
                execution_time_ms,
                throughput,
                number,
            }),
        }
    }

    fn error(message: String) -> Self {
        Self {
            factors: None,
            error: Some(message),
            metadata: None,
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), LambdaError> {
    lambda_runtime::run(service_fn(handler)).await
}

async fn handler(event: LambdaEvent<FactorsRequest>) -> Result<FactorsResponse, LambdaError> {
    let start_time = std::time::Instant::now();
    let request = event.payload;

    match find_factors(request.number) {
        Ok(factors) => Ok(FactorsResponse::success(
            factors,
            request.number,
            start_time.elapsed(),
        )),
        Err(e) => Ok(FactorsResponse::error(e.to_string())),
    }
}

pub fn find_factors(number: u32) -> Result<Vec<u32>, FactorsError> {
    if !(1..=MAX_NUMBER).contains(&number) {
        return Err(FactorsError::InvalidNumber(number));
    }

    let mut factors = Vec::new();

    // Iterate from 1 to the square root of the number
    for i in 1..=(number as f64).sqrt() as u32 {
        if number % i == 0 {
            factors.push(i); // Add the divisor
            if i != number / i {
                factors.push(number / i); // Add the quotient
            }
        }
    }

    // Sort the factors for better readability
    factors.sort();
    Ok(factors)
}
