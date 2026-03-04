use crate::error::Result;
use crate::store::IssueStore;
use crate::types::{Priority, Status};
use chrono::Utc;
use clap::Args;

#[derive(Args)]
pub struct UpdateArgs {
    /// Issue ID
    id: String,
    
    /// New status
    #[arg(long)]
    status: Option<String>,
    
    /// Change priority (P0, P1, P2, P3)
    #[arg(long)]
    priority: Option<String>,
    
    /// Change assignee
    #[arg(long)]
    assignee: Option<String>,
    
    /// Add notes
    #[arg(long)]
    notes: Option<String>,
    
    /// Output as JSON
    #[arg(long)]
    json: bool,
}

pub fn execute(args: UpdateArgs) -> Result<()> {
    let store = IssueStore::new()?;
    let mut issue = store.get(&args.id)?;
    
    let mut changed = false;
    
    // 更新 status
    if let Some(status_str) = args.status {
        let new_status = match status_str.to_lowercase().as_str() {
            "pending" => Status::Pending,
            "in_progress" | "inprogress" => Status::InProgress,
            "blocked" => Status::Blocked,
            "pending_review" | "pendingreview" => Status::PendingReview,
            "done" => Status::Done,
            _ => {
                eprintln!("Invalid status: {}", status_str);
                return Ok(());
            }
        };
        
        if issue.status != new_status {
            issue.status = new_status.clone();
            issue.history.push(format!(
                "{}: Status changed to {:?}",
                Utc::now().format("%Y-%m-%d %H:%M"),
                new_status
            ));
            changed = true;
        }
    }
    
    // 更新 priority
    if let Some(priority_str) = args.priority {
        let new_priority = match priority_str.to_uppercase().as_str() {
            "P0" => Priority::P0,
            "P1" => Priority::P1,
            "P2" => Priority::P2,
            "P3" => Priority::P3,
            _ => {
                eprintln!("Invalid priority: {}", priority_str);
                return Ok(());
            }
        };
        
        if issue.priority != new_priority {
            issue.history.push(format!(
                "{}: Priority changed to {:?}",
                Utc::now().format("%Y-%m-%d %H:%M"),
                new_priority
            ));
            issue.priority = new_priority;
            changed = true;
        }
    }
    
    // 更新 assignee
    if let Some(new_assignee) = args.assignee {
        if issue.assignee != new_assignee {
            issue.history.push(format!(
                "{}: Assignee changed from {} to {}",
                Utc::now().format("%Y-%m-%d %H:%M"),
                issue.assignee,
                new_assignee
            ));
            issue.assignee = new_assignee;
            changed = true;
        }
    }
    
    // 添加 notes
    if let Some(notes) = args.notes {
        if !issue.notes.is_empty() {
            issue.notes.push_str("\n\n");
        }
        issue.notes.push_str(&notes);
        issue.history.push(format!(
            "{}: Notes added",
            Utc::now().format("%Y-%m-%d %H:%M")
        ));
        changed = true;
    }
    
    if changed {
        issue.updated = Utc::now();
        store.save(&issue)?;
        
        if args.json {
            println!("{}", serde_json::to_string_pretty(&issue)?);
        } else {
            println!("✓ Updated issue {}", issue.id);
        }
    } else {
        println!("No changes made.");
    }
    
    Ok(())
}
