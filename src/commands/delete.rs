use crate::error::Result;
use crate::store::IssueStore;
use clap::Args;
use std::io::{self, Write};

#[derive(Args)]
pub struct DeleteArgs {
    /// Issue ID
    id: String,
    
    /// Skip confirmation
    #[arg(short, long)]
    yes: bool,
    
    /// Output as JSON
    #[arg(long)]
    json: bool,
}

pub fn execute(args: DeleteArgs) -> Result<()> {
    let store = IssueStore::new()?;
    
    // 檢查 issue 是否存在
    let issue = store.get(&args.id)?;
    
    // 確認刪除
    if !args.yes {
        print!("Delete issue {} - {}? [y/N] ", issue.id, issue.title);
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        if !input.trim().eq_ignore_ascii_case("y") {
            println!("Cancelled.");
            return Ok(());
        }
    }
    
    // 刪除
    store.delete(&args.id)?;
    
    if args.json {
        println!("{{\"deleted\": \"{}\"}}", args.id);
    } else {
        println!("✓ Deleted issue {}", args.id);
    }
    
    Ok(())
}
