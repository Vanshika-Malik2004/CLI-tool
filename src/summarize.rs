use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::env;

/// A single chat message (used for both request and response)
#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

/// Request body for OpenAI chat completions API
#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
}

/// Response body (we only care about `choices[0].message.content`)
#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: Message,
}

/// Summarize the given text using OpenAI's Chat Completions API.
///
/// Returns Ok(summary_string) or Err(error_message).
pub async fn summarize_text(text: &str) -> Result<String, String> {
    // 1. Read API key from env variable
    let api_key = env::var("OPENAI_API_KEY")
        .map_err(|_| "OPENAI_API_KEY not set in environment".to_string())?;

    // 2. Build HTTP client
    let client = Client::new();

    // 3. Build request body
    let body = ChatRequest {
        model: "gpt-4o-mini".to_string(),
        messages: vec![
            Message {
                role: "system".to_string(),
                content: "You are a helpful assistant that summarizes text into a short, clear paragraph."
                    .to_string(),
            },
            Message {
                role: "user".to_string(),
                content: format!("Please summarize this text:\n\n{text}"),
            },
        ],
    };

    // 4. Send POST request to OpenAI API
    let resp = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("HTTP request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("API returned status code {}", resp.status()));
    }

    // 5. Parse JSON response
    let parsed: ChatResponse = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse JSON: {e}"))?;

    // 6. Extract the first choice's message content
    let first_choice = parsed
        .choices
        .get(0)
        .ok_or_else(|| "No choices in response".to_string())?;

    Ok(first_choice.message.content.clone())
}
