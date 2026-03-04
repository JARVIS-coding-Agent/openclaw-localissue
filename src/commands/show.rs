use crate::error::Result;
use crate::store::IssueStore;
use clap::Args;
use colored::Colorize;

#[derive(Args)]
pub struct ShowArgs {
    /// Issue ID
    id: String,
    
    /// Output as JSON
    #[arg(long)]
    json: bool,
}

pub fn execute(args: ShowArgs) -> Result<()> {
    let store = IssueStore::new()?;
    let issue = store.get(&args.id)?;
    
    if args.json {
        println!("{}", serde_json::to_string_pretty(&issue)?);
    } else {
        println!("{}", "=".repeat(60).bright_blue());
        println!("{} {}", "Issue:".bold(), issue.id.bright_cyan());
        println!("{} {}", "Title:".bold(), issue.title);
        println!("{} {:?}", "Status:".bold(), issue.status);
        println!("{} {:?}", "Priority:".bold(), issue.priority);
        println!("{} {:?}", "Type:".bold(), issue.issue_type);
        println!("{} {}", "Assignee:".bold(), issue.assignee);
        println!("{} {}", "Created:".bold(), issue.created.format("%Y-%m-%d %H:%M"));
        println!("{} {}", "Updated:".bold(), issue.updated.format("%Y-%m-%d %H:%M"));
        
        if !issue.tags.is_empty() {
            println!("{} {}", "Tags:".bold(), issue.tags.join(", "));
        }
        
        if !issue.dependencies.is_empty() {
            println!("{} {}", "Dependencies:".bold(), issue.dependencies.join(", "));
        }
        
        println!("{}", "=".repeat(60).bright_blue());
        println!();
        
        if !issue.description.is_empty() {
            println!("{}", "Description:".bold().underline());
            println!("{}", issue.description);
            println!();
        }
        
        if !issue.tasks.is_empty() {
            println!("{}", "Tasks:".bold().underline());
            for task in &issue.tasks {
                println!("  - {}", task);
            }
            println!();
        }
        
        if !issue.completion_criteria.is_empty() {
            println!("{}", "Completion Criteria:".bold().underline());
            println!("{}", issue.completion_criteria);
            println!();
        }
        
        if !issue.notes.is_empty() {
            println!("{}", "Notes:".bold().underline());
            println!("{}", issue.notes);
            println!();
        }
        
        if !issue.history.is_empty() {
            println!("{}", "History:".bold().underline());
            for entry in &issue.history {
                println!("  - {}", entry);
            }
        }
    }
    
    Ok(())
}
