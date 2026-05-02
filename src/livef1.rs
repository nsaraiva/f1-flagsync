use reqwest::{
    cookie::Jar,
    header::{HeaderMap, HeaderValue, ACCEPT_ENCODING, USER_AGENT},
    Url,
};
use serde::Deserialize;
use futures::{SinkExt, StreamExt};
use serde_json::json;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::{
    client::IntoClientRequest,
    http::header::COOKIE,
    Message,
};
use std::sync::Arc;
use reqwest::cookie::CookieStore;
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

#[derive(Debug)]
pub struct NegotiationContext {
    pub connection_token: String,
    pub cookie_header: String,
}

pub async fn negotiate_live_timing_session() -> Result<NegotiationContext, Box<dyn std::error::Error>> {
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
        .cookie_provider(Arc::clone(&cookie_jar))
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

    let base_url = Url::parse("https://livetiming.formula1.com")?;
    let cookie_header = cookie_jar
        .cookies(&base_url)
        .and_then(|v| v.to_str().ok().map(str::to_owned))
        .unwrap_or_default();

    Ok(NegotiationContext {
        connection_token: negotiate.connection_token,
        cookie_header,
    })
}

pub async fn connect_live_timing_session() -> Result<(), Box<dyn std::error::Error>> {
    // First, negotiate the connection
    let ctx = negotiate_live_timing_session().await?;
    println!("Token: {}", ctx.connection_token);
    println!("Cookie: {}", ctx.cookie_header);

    let hub = urlencoding::encode(r#"[{"name":"Streaming"}]"#);
    let token = urlencoding::encode(&ctx.connection_token);

    let ws_url = format!(
        "wss://livetiming.formula1.com/signalr/connect?transport=webSockets&clientProtocol=1.5&connectionToken={}&connectionData={}",
        token, hub
    );

    println!("Connecting to: {}", ws_url);
    let mut request = ws_url.into_client_request()?;
    request.headers_mut().insert("User-Agent", "BestHTTP".parse()?);
    request.headers_mut().insert("Accept-Encoding", "gzip,identity".parse()?);
    request.headers_mut().insert("Cookie", ctx.cookie_header.parse()?);
    let (mut socket, _response) = match connect_async(request).await {
        Ok(pair) => pair,
        Err(e) => {
            println!("connect_async error: {}", e);
            return Err(Box::new(e));
        }
    };
    println!("WebSocket handshake status: {}", _response.status());
    for (name, value) in _response.headers() {
        println!("Handshake header: {}: {:?}", name, value);
    }

    let subscribe = json!({
        "H": "Streaming",
        "M": "Subscribe",
        "A": [["TrackStatus"]],
        "I": 1
    });

    socket.send(Message::Text(subscribe.to_string())).await?;

    while let Some(msg) = socket.next().await {
        match msg? {
            Message::Text(text) => println!("TEXT: {}", text),
            Message::Binary(bin) => println!("BINARY: {} bytes", bin.len()),
            Message::Ping(_) | Message::Pong(_) => {},
            Message::Close(frame) => { println!("CLOSE: {:?}", frame); break; },
            _ => {}
        }
    }


    println!("WebSocket stream ended (socket.next returned None)");

    Ok(())
}