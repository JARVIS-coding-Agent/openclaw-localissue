use crate::error::{IssueError, Result};
use crate::types::Issue;
use serde_yaml;

pub fn parse_issue(content: &str) -> Result<Issue> {
    // 簡單的 frontmatter 解析
    if !content.starts_with("---\n") {
        return Err(IssueError::InvalidFormat("Missing frontmatter".to_string()));
    }
    
    let parts: Vec<&str> = content.splitn(3, "---\n").collect();
    if parts.len() < 3 {
        return Err(IssueError::InvalidFormat("Invalid frontmatter format".to_string()));
    }
    
    // 解析 YAML frontmatter
    let mut issue: Issue = serde_yaml::from_str(parts[1])?;
    
    // 解析 Markdown body
    let body = parts[2];
    parse_body(&mut issue, body);
    
    Ok(issue)
}

fn parse_body(issue: &mut Issue, body: &str) {
    let mut current_section = String::new();
    let mut current_content = String::new();
    
    for line in body.lines() {
        if line.starts_with("## ") {
            // 保存前一個 section
            save_section(issue, &current_section, &current_content);
            
            // 開始新 section
            current_section = line[3..].trim().to_string();
            current_content.clear();
        } else {
            current_content.push_str(line);
            current_content.push('\n');
        }
    }
    
    // 保存最後一個 section
    save_section(issue, &current_section, &current_content);
}

fn save_section(issue: &mut Issue, section: &str, content: &str) {
    let content = content.trim();
    if content.is_empty() {
        return;
    }
    
    match section {
        "Description" => issue.description = content.to_string(),
        "Tasks" => {
            issue.tasks = content
                .lines()
                .filter(|l| l.starts_with("- "))
                .map(|l| l[2..].to_string())
                .collect();
        }
        "Completion Criteria" => issue.completion_criteria = content.to_string(),
        "Notes" => issue.notes = content.to_string(),
        "History" => {
            issue.history = content
                .lines()
                .filter(|l| l.starts_with("- "))
                .map(|l| l[2..].to_string())
                .collect();
        }
        _ => {}
    }
}

pub fn serialize_issue(issue: &Issue) -> Result<String> {
    // 序列化 frontmatter
    let frontmatter = serde_yaml::to_string(&issue)?;
    
    // 構建 Markdown body
    let mut body = String::new();
    
    body.push_str("## Description\n");
    body.push_str(&issue.description);
    body.push_str("\n\n");
    
    if !issue.tasks.is_empty() {
        body.push_str("## Tasks\n");
        for task in &issue.tasks {
            body.push_str("- ");
            body.push_str(task);
            body.push('\n');
        }
        body.push('\n');
    }
    
    body.push_str("## Completion Criteria\n");
    body.push_str(&issue.completion_criteria);
    body.push_str("\n\n");
    
    if !issue.notes.is_empty() {
        body.push_str("## Notes\n");
        body.push_str(&issue.notes);
        body.push_str("\n\n");
    }
    
    body.push_str("## History\n");
    for entry in &issue.history {
        body.push_str("- ");
        body.push_str(entry);
        body.push('\n');
    }
    
    Ok(format!("---\n{}---\n\n{}", frontmatter, body))
}
