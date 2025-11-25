use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ProcessRequest {
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProcessResponse {
    pub processed_text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScrapeRequest {
    pub url: String,
    pub summarize: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScrapeResponse {
    pub url: String,
    pub raw_html: String,
    pub text: String,
    pub summary: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SummarizeRequest {
    pub text: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SummarizeResponse {
    pub summary: String,
}
