pub mod process;
pub mod scrape;
pub mod summarize;
pub mod models;

pub use process::clean_text;
pub use scrape::{scrape_url, ScrapeResult};
pub use summarize::summarize_text;
