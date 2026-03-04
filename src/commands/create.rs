use crate::error::Result;
use crate::store::IssueStore;
use crate::types::{Issue, IssueType, Priority};
use chrono::Utc;
use clap::Args;

#[derive(Args)]
pub struct CreateArgs {
    /// Issue title
    #[arg(long)]
    title: String,
    
    /// Priority (P0, P1, P2, P3)
    #[arg(long, default_value = "P2")]
    priority: String,
    
    /// Type (feature, bugfix, refactor, docs, test)
    #[arg(long, default_value = "feature")]
    r#type: String,
    
    /// Assignee
    #[arg(long, default_value = "agent-main")]
    assignee: String,
    
    /// Description
    #[arg(long)]
    description: Option<String>,
    
    /// Output as JSON
    #[arg(long)]
    json: bool,
}

pub fn execute(args: CreateArgs) -> Result<()> {
    let store = IssueStore::new()?;
    let id = store.next_id()?;
    
    let mut issue = Issue::new(id.clone(), args.title);
    
    // 設定 priority
    issue.priority = match args.priority.to_uppercase().as_str() {
        "P0" => Priority::P0,
        "P1" => Priority::P1,
        "P2" => Priority::P2,
        "P3" => Priority::P3,
        _ => Priority::P2,
    };
    
    // 設定 type
    issue.issue_type = match args.r#type.to_lowercase().as_str() {
        "feature" => IssueType::Feature,
        "bugfix" => IssueType::Bugfix,
        "refactor" => IssueType::Refactor,
        "docs" => IssueType::Docs,
        "test" => IssueType::Test,
        _ => IssueType::Feature,
    };
    
    // 設定 assignee
    issue.assignee = args.assignee;
    
    // 設定 description
    if let Some(desc) = args.description {
        issue.description = desc;
    }
    
    // 保存
    store.save(&issue)?;
    
    if args.json {
        println!("{}", serde_json::to_string_pretty(&issue)?);
    } else {
        println!("✓ Created issue {} - {}", id, issue.title);
    }
    
    Ok(())
}
