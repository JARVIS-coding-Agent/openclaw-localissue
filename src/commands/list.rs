use crate::error::Result;
use crate::store::IssueStore;
use crate::types::{Priority, Status};
use clap::Args;
use comfy_table::{Table, presets::UTF8_FULL};
use colored::Colorize;

#[derive(Args)]
pub struct ListArgs {
    /// Filter by status (comma-separated: pending,in_progress,blocked,pending_review,done)
    #[arg(long)]
    status: Option<String>,
    
    /// Filter by priority (comma-separated: P0,P1,P2,P3)
    #[arg(long)]
    priority: Option<String>,
    
    /// Output as JSON
    #[arg(long)]
    json: bool,
}

pub fn execute(args: ListArgs) -> Result<()> {
    let store = IssueStore::new()?;
    
    // 解析過濾條件
    let status_filter = args.status.as_ref().map(|s| {
        s.split(',')
            .filter_map(|s| match s.trim().to_lowercase().as_str() {
                "pending" => Some(Status::Pending),
                "in_progress" | "inprogress" => Some(Status::InProgress),
                "blocked" => Some(Status::Blocked),
                "pending_review" | "pendingreview" => Some(Status::PendingReview),
                "done" => Some(Status::Done),
                _ => None,
            })
            .collect()
    });
    
    let priority_filter = args.priority.as_ref().map(|p| {
        p.split(',')
            .filter_map(|p| match p.trim().to_uppercase().as_str() {
                "P0" => Some(Priority::P0),
                "P1" => Some(Priority::P1),
                "P2" => Some(Priority::P2),
                "P3" => Some(Priority::P3),
                _ => None,
            })
            .collect()
    });
    
    let issues = store.filter(status_filter, priority_filter)?;
    
    if args.json {
        println!("{}", serde_json::to_string_pretty(&issues)?);
    } else {
        if issues.is_empty() {
            println!("No issues found.");
            return Ok(());
        }
        
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec!["ID", "Priority", "Status", "Title"]);
        
        for issue in issues {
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

fn format_status(status: &Status) -> String {
    match status {
        Status::Pending => "pending".yellow().to_string(),
        Status::InProgress => "in_progress".blue().to_string(),
        Status::Blocked => "blocked".red().to_string(),
        Status::PendingReview => "pending_review".cyan().to_string(),
        Status::Done => "done".green().to_string(),
    }
}

fn format_priority(priority: &Priority) -> String {
    match priority {
        Priority::P0 => "P0".red().bold().to_string(),
        Priority::P1 => "P1".yellow().to_string(),
        Priority::P2 => "P2".normal().to_string(),
        Priority::P3 => "P3".dimmed().to_string(),
    }
}
