mod commands;
mod error;
mod store;
mod types;

use clap::{Parser, Subcommand};
use error::Result;

#[derive(Parser)]
#[command(name = "localissue")]
#[command(version = "0.1.0")]
#[command(about = "Local issue management CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new issue
    Create(commands::create::CreateArgs),
    
    /// List issues
    List(commands::list::ListArgs),
    
    /// Show issue details
    Show(commands::show::ShowArgs),
    
    /// Update an issue
    Update(commands::update::UpdateArgs),
    
    /// Delete an issue
    Delete(commands::delete::DeleteArgs),
    
    /// Search issues
    Search(commands::search::SearchArgs),
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Create(args) => commands::create::execute(args),
        Commands::List(args) => commands::list::execute(args),
        Commands::Show(args) => commands::show::execute(args),
        Commands::Update(args) => commands::update::execute(args),
        Commands::Delete(args) => commands::delete::execute(args),
        Commands::Search(args) => commands::search::execute(args),
    }
}
