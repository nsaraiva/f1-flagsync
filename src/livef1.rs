use reqwest::header::{HeaderMap, HeaderValue, ACCEPT_ENCODING, USER_AGENT};
use serde::Deserialize;
use reqwest::cookie::Jar;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
struct NegotiateResponse {
    #[serde(rename = "Url")]
    url: String,

    #[serde(rename = "ConnectionToken")]
    connection_token: String,

    #[serde(rename = "ConnectionId")]
    connection_id: String,

    #[serde(rename = "KeepAliveTimeout")]
    keep_alive_timeout: Option<f64>,

    #[serde(rename = "DisconnectTimeout")]
    disconnect_timeout: Option<f64>,

    #[serde(rename = "ConnectionTimeout")]
    connection_timeout: Option<f64>,

    #[serde(rename = "TryWebSockets")]
    try_websockets: bool,

    #[serde(rename = "ProtocolVersion")]
    protocol_version: String,

    #[serde(rename = "TransportConnectTimeout")]
    transport_connect_timeout: Option<f64>,

    #[serde(rename = "LongPollDelay")]
    long_poll_delay: Option<f64>,
}

pub async fn negotiate_live_timing_session() -> Result<(), Box<dyn std::error::Error>> {
    let hub = r#"[{"name":"Streaming"}]"#;
    let connection_data = urlencoding::encode(hub);

    let negotiate_url = format!(
        "https://livetiming.formula1.com/signalr/negotiate?connectionData={}&clientProtocol=1.5",
        connection_data
    );

    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static("BestHTTP"));
    headers.insert(ACCEPT_ENCODING, HeaderValue::from_static("gzip,identity"));

    let cookie_jar = Arc::new(Jar::default());
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .cookie_provider(cookie_jar)
        .build()?;

    let response = client.get(&negotiate_url).send().await?;
    let response = response.error_for_status()?;

    let negotiate: NegotiateResponse = response.json().await?;

    println!("Url: {}", negotiate.url);
    println!("ConnectionToken: {}", negotiate.connection_token);
    println!("ConnectionId: {}", negotiate.connection_id);
    println!("TryWebSockets: {}", negotiate.try_websockets);
    println!("ProtocolVersion: {}", negotiate.protocol_version);
    println!("KeepAliveTimeout: {:?}", negotiate.keep_alive_timeout);
    println!("DisconnectTimeout: {:?}", negotiate.disconnect_timeout);
    println!("ConnectionTimeout: {:?}", negotiate.connection_timeout);
    println!(
        "TransportConnectTimeout: {:?}",
        negotiate.transport_connect_timeout
    );
    println!("LongPollDelay: {:?}", negotiate.long_poll_delay);

    Ok(())
}