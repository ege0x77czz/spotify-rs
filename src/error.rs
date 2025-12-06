use thiserror::Error;

#[derive(Error, Debug)]
pub enum SpotifyError {
    #[error("http request failed: {0}")]
    Request(#[from] reqwest::Error),
    
    #[error("failed to parse json: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("no access token set")]
    NoToken,
    
    #[error("api error: {status} - {message}")]
    Api { status: u16, message: String },
}

pub type Result<T> = std::result::Result<T, SpotifyError>;

