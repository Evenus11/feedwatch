use clap::{Parser, Subcommand};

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
                Some(title) => {
                    title.content
                }
                None => {
                 "Untitled Feed".to_string()
                }
            };
            storage::add_feed(&conn, &url, &title)?;
            println!("Added feed: {}", title);
        }
        Commands::List => {
            println!("Listing feeds")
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

