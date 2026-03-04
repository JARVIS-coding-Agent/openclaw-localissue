use crate::error::Result;
use crate::store::IssueStore;
use clap::Args;
use comfy_table::{Table, presets::UTF8_FULL};
use colored::Colorize;

#[derive(Args)]
pub struct SearchArgs {
    /// Search query
    query: String,
    
    /// Output as JSON
    #[arg(long)]
    json: bool,
}

pub fn execute(args: SearchArgs) -> Result<()> {
    let store = IssueStore::new()?;
    let issues = store.list()?;
    
    let query_lower = args.query.to_lowercase();
    
    // 搜尋 title, description, notes
    let results: Vec<_> = issues
        .into_iter()
        .filter(|issue| {
            issue.title.to_lowercase().contains(&query_lower)
                || issue.description.to_lowercase().contains(&query_lower)
                || issue.notes.to_lowercase().contains(&query_lower)
                || issue.tags.iter().any(|t| t.to_lowercase().contains(&query_lower))
        })
        .collect();
    
    if args.json {
        println!("{}", serde_json::to_string_pretty(&results)?);
    } else {
        if results.is_empty() {
            println!("No issues found matching '{}'.", args.query);
            return Ok(());
        }
        
        println!("Found {} issue(s) matching '{}':\n", results.len(), args.query);
        
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec!["ID", "Priority", "Status", "Title"]);
        
        for issue in results {
            let status_str = format_status(&issue.status);
            let priority_str = format_priority(&issue.priority);
            
            table.add_row(vec![
                issue.id,
                priority_str,
                status_str,
                issue.title,
            ]);
        }
        
        println!("{table}");
    }
    
    Ok(())
}

fn format_status(status: &crate::types::Status) -> String {
    match status {
        crate::types::Status::Pending => "pending".yellow().to_string(),
        crate::types::Status::InProgress => "in_progress".blue().to_string(),
        crate::types::Status::Blocked => "blocked".red().to_string(),
        crate::types::Status::PendingReview => "pending_review".cyan().to_string(),
        crate::types::Status::Done => "done".green().to_string(),
    }
}

fn format_priority(priority: &crate::types::Priority) -> String {
    match priority {
        crate::types::Priority::P0 => "P0".red().bold().to_string(),
        crate::types::Priority::P1 => "P1".yellow().to_string(),
        crate::types::Priority::P2 => "P2".normal().to_string(),
        crate::types::Priority::P3 => "P3".dimmed().to_string(),
    }
}
