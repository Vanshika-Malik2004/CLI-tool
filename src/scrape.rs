use reqwest::Client;
use scraper::{Html, Selector};
use crate::process::clean_text;
pub struct ScrapeResult {
    pub url: String,
    pub raw_html: String,
    pub text: String, 
}
pub async fn scrape_url(client: &Client, url: &str) -> Result<ScrapeResult, reqwest::Error> {
    let html = client
        .get(url)
        .send()
        .await?
        .text()
        .await?;
    let document = Html::parse_document(&html);
    let body_selector = Selector::parse("body")
        .expect("failed to create body selector");
    let body_text = document
        .select(&body_selector)
        .next()
        .map(|el| el.text().collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    let cleaned_text = clean_text(&body_text);

    Ok(ScrapeResult {
        url: url.to_string(),
        raw_html: html,
        text: cleaned_text,
    })
}
