use clap::{Parser, Subcommand};

mod feed;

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

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { url } => {
            let res = feed::fetch(&url);
            match res {
                Ok(content) => {
                    let parse_result = feed::parse(&content);
                    match parse_result {
                        Ok(feed) => {
                            println!("{:#?}", &feed);
                        },
                        Err(e) => eprintln!("Error parsing feed: {}", e),
                    }

                },
                Err(e) => eprintln!("Error fetching feed: {}", e),
            }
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

}
