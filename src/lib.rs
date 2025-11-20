// Copyright 2023 Salesforce, Inc. All rights reserved.
mod generated;

use std::str::FromStr;

use anyhow::{anyhow, Result};

use pdk::hl::*;
use pdk::logger;

use crate::generated::config::Config;

async fn make_https_call(client: HttpClient,service: &Service) -> Result<()> {

    logger::info!("About to make HTTPS Call");
    let response = client
        .request(service)
        .get()
        .await?;

    // Log the successful request if needed
    logger::info!("Received response with status: {}", response.status_code());
    logger::info!("Received response with body: {}", String::from_utf8_lossy(response.body()));
    
    Ok(())
}

// This filter shows how to log a specific request header.
// You can extend the function and use the configurations exposed in config.rs file
async fn request_filter(client: HttpClient, service: &Service) -> Flow<()> {
    match make_https_call(client, &service).await {
        Ok(_) => Flow::Continue(()), // Continue the flow if no errors
        Err(e) => {
            logger::error!("Error returned: {}", e);
            Flow::Break(Response::new(500))
        }
    }
}

#[entrypoint]
async fn configure(launcher: Launcher, Configuration(bytes): Configuration) -> Result<()> {
    let config: Config = serde_json::from_slice(&bytes).map_err(|err| {
        anyhow!(
            "Failed to parse configuration '{}'. Cause: {}",
            String::from_utf8_lossy(&bytes),
            err
        )
    })?;

    // Create a service pointing to the upstream that requires custom tls configuration.
    let service = Service::from(
        &config.service.name,
        &config.service.namespace,
        Uri::from_str(&config.service.url)?,
    ); 

    let filter = on_request(|client| request_filter( client, &service));

    launcher.launch(filter).await?;
    Ok(())
}
