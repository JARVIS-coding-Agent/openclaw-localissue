use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    InProgress,
    Blocked,
    PendingReview,
    Done,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Priority {
    P0,
    P1,
    P2,
    P3,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum IssueType {
    Feature,
    Bugfix,
    Refactor,
    Docs,
    Test,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub id: String,
    pub title: String,
    pub status: Status,
    pub priority: Priority,
    #[serde(rename = "type")]
    pub issue_type: IssueType,
    pub assignee: String,
    pub created: DateTime<Utc>,
    pub updated: DateTime<Utc>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub auto_complete: bool,
    #[serde(default)]
    pub requires_approval: bool,
    #[serde(default)]
    pub dependencies: Vec<String>,
    pub github_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due: Option<DateTime<Utc>>,
    
    // Markdown body
    #[serde(skip)]
    pub description: String,
    #[serde(skip)]
    pub tasks: Vec<String>,
    #[serde(skip)]
    pub completion_criteria: String,
    #[serde(skip)]
    pub notes: String,
    #[serde(skip)]
    pub history: Vec<String>,
}

impl Issue {
    pub fn new(id: String, title: String) -> Self {
        let now = Utc::now();
        Self {
            id,
            title,
            status: Status::Pending,
            priority: Priority::P2,
            issue_type: IssueType::Feature,
            assignee: "agent-main".to_string(),
            created: now,
            updated: now,
            tags: Vec::new(),
            auto_complete: false,
            requires_approval: false,
            dependencies: Vec::new(),
            github_url: None,
            due: None,
            description: String::new(),
            tasks: Vec::new(),
            completion_criteria: String::new(),
            notes: String::new(),
            history: vec![format!("{}: Created", now.format("%Y-%m-%d %H:%M"))],
        }
    }
}
