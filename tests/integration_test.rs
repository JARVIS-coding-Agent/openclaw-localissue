use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn test_dir() -> PathBuf {
    let dir = PathBuf::from("/tmp/localissue-test");
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn localissue() -> Command {
    let mut cmd = Command::new("cargo");
    cmd.arg("run").arg("--").current_dir(env!("CARGO_MANIFEST_DIR"));
    cmd
}

#[test]
fn test_create_and_list() {
    let test_dir = test_dir();
    std::env::set_var("HOME", test_dir.to_str().unwrap());
    
    // Create issue
    let output = localissue()
        .args(&["create", "--title", "Test Issue", "--priority", "P1"])
        .output()
        .unwrap();
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Created issue"));
}

#[test]
fn test_search() {
    let test_dir = test_dir();
    std::env::set_var("HOME", test_dir.to_str().unwrap());
    
    // Create issues
    localissue()
        .args(&["create", "--title", "Rust Implementation"])
        .output()
        .unwrap();
    
    // Search
    let output = localissue()
        .args(&["search", "rust", "--json"])
        .output()
        .unwrap();
    
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Rust Implementation"));
}
