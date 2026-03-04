use crate::error::{IssueError, Result};
use crate::store::parser::{parse_issue, serialize_issue};
use crate::types::{Issue, Priority, Status};
use std::fs;
use std::path::{Path, PathBuf};

pub struct IssueStore {
    base_path: PathBuf,
}

impl IssueStore {
    pub fn new() -> Result<Self> {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
        let base_path = Path::new(&home).join(".openclaw/issues");
        
        // 確保目錄存在
        fs::create_dir_all(&base_path)?;
        
        Ok(Self { base_path })
    }
    
    pub fn get(&self, id: &str) -> Result<Issue> {
        let path = self.issue_path(id);
        if !path.exists() {
            return Err(IssueError::NotFound(id.to_string()));
        }
        
        let content = fs::read_to_string(&path)?;
        parse_issue(&content)
    }
    
    pub fn save(&self, issue: &Issue) -> Result<()> {
        let path = self.issue_path(&issue.id);
        let content = serialize_issue(issue)?;
        fs::write(&path, content)?;
        Ok(())
    }
    
    pub fn list(&self) -> Result<Vec<Issue>> {
        let mut issues = Vec::new();
        
        for entry in fs::read_dir(&self.base_path)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.extension().and_then(|s| s.to_str()) == Some("md") {
                let filename = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
                
                // 跳過 .template.md
                if filename.starts_with('.') {
                    continue;
                }
                
                if let Ok(content) = fs::read_to_string(&path) {
                    if let Ok(issue) = parse_issue(&content) {
                        issues.push(issue);
                    }
                }
            }
        }
        
        // 按 ID 排序
        issues.sort_by(|a, b| a.id.cmp(&b.id));
        
        Ok(issues)
    }
    
    pub fn filter(
        &self,
        status: Option<Vec<Status>>,
        priority: Option<Vec<Priority>>,
    ) -> Result<Vec<Issue>> {
        let issues = self.list()?;
        
        Ok(issues
            .into_iter()
            .filter(|issue| {
                if let Some(ref statuses) = status {
                    if !statuses.contains(&issue.status) {
                        return false;
                    }
                }
                
                if let Some(ref priorities) = priority {
                    if !priorities.contains(&issue.priority) {
                        return false;
                    }
                }
                
                true
            })
            .collect())
    }
    
    pub fn delete(&self, id: &str) -> Result<()> {
        let path = self.issue_path(id);
        if !path.exists() {
            return Err(IssueError::NotFound(id.to_string()));
        }
        
        fs::remove_file(&path)?;
        Ok(())
    }
    
    pub fn next_id(&self) -> Result<String> {
        let issues = self.list()?;
        
        let max_id = issues
            .iter()
            .filter_map(|issue| issue.id.parse::<u32>().ok())
            .max()
            .unwrap_or(0);
        
        Ok(format!("{:03}", max_id + 1))
    }
    
    fn issue_path(&self, id: &str) -> PathBuf {
        self.base_path.join(format!("{}.md", id))
    }
}
