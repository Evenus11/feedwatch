use clap::{Parser, Subcommand};

use crate::storage::Subscription;

mod feed;
mod storage;

#[derive(Subcommand)]
enum Commands {
    Add { url: String },
    List,
    Fetch,
    New,
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let conn = storage::init()?;

    match cli.command {
        Commands::Add { url } => {
            let feed = feed::retrieve(&url)?;
            let title = match feed.title {
                Some(title) => title.content,
                None => "Untitled Feed".to_string(),
            };
            storage::add_feed(&conn, &url, &title)?;
            println!("Added feed: {}", title);
        }
        Commands::List => {
           let list = storage::list_feeds(&conn)?;
            for n in list{
                println!("{}|{}|{}",n.id, n.title, n.url);
            }
        }
        Commands::Fetch => {
            println!("Fetching feeds")
        }
        Commands::New => {
            println!("Displaying new articles")
        }
    }

    Ok(())
}
