use clap::{Parser, Subcommand};
use reqwest::Client;
use serde::Serialize;

use hello::{clean_text, scrape_url, summarize_text, ScrapeResult};

/// Top-level CLI definition
#[derive(Parser, Debug)]
#[command(name = "rust-ai-tool")]
#[command(about = "AI Automation CLI + API Toolkit in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

/// CLI subcommands
#[derive(Subcommand, Debug)]
enum Commands {
    /// Clean / normalize text
    Process {
        text: String,
    },

    /// Scrape a URL and extract readable text
    Scrape {
        /// The URL to scrape
        url: String,

        /// Whether to summarize the scraped text using the AI API
        #[arg(long)]
        summarize: bool,

        /// Output as JSON instead of plain text
        #[arg(long)]
        json: bool,
    },

    /// Summarize raw text using the AI API
    Summarize {
        text: String,
    },
}

#[tokio::main]
async fn main() {
    // Load .env (for OPENAI_API_KEY)
    dotenvy::dotenv().ok();

    let cli = Cli::parse();

    match cli.command {
        Commands::Process { text } => {
            let cleaned = clean_text(&text);
            println!("{cleaned}");
        }

        Commands::Scrape { url, summarize, json } => {
            let client = Client::new();
            match scrape_url(&client, &url).await {
                Ok(result) => {
                    // Optional summary
                    let mut summary_opt: Option<String> = None;

                    if summarize {
                        match summarize_text(&result.text).await {
                            Ok(s) => {
                                summary_opt = Some(s);
                            }
                            Err(e) => {
                                eprintln!("Error summarizing scraped text: {e}");
                            }
                        }
                    }

                    if json {
                        // JSON output struct
                        #[derive(Serialize)]
                        struct CliScrapeOutput {
                            url: String,
                            text: String,
                            summary: Option<String>,
                        }

                        let out = CliScrapeOutput {
                            url: result.url.clone(),
                            text: result.text.clone(),
                            summary: summary_opt.clone(),
                        };

                        match serde_json::to_string_pretty(&out) {
                            Ok(s) => println!("{s}"),
                            Err(e) => eprintln!("Failed to serialize JSON: {e}"),
                        }
                    } else {
                        // Human-friendly output
                        print_scrape_result(&result);

                        if let Some(summary) = summary_opt {
                            println!();
                            println!("--- Summary ---");
                            println!("{summary}");
                        }
                    }
                }
                Err(e) => eprintln!("Error scraping {url}: {e}"),
            }
        }

        Commands::Summarize { text } => {
            match summarize_text(&text).await {
                Ok(summary) => println!("{summary}"),
                Err(e) => eprintln!("Error summarizing text: {e}"),
            }
        }
    }
}

fn print_scrape_result(result: &ScrapeResult) {
    println!("URL: {}", result.url);
    println!("----------------------");
    println!("{}", result.text);
}
