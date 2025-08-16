use std::fs::{self, File, OpenOptions};
use std::io::{self, Write, BufRead, BufReader};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

// ✅ Backup file function
fn backup_file(filename: &str) -> io::Result<()> {
    let filepath = format!("backup/{}", filename);
    let backup_path = format!("backup/{}.bak", filename);

    if !Path::new(&filepath).exists() {
        println!("Error: File '{}' does not exist.", filename);
        return Ok(());
    }

    let in_file = File::open(&filepath)?;
    let reader = BufReader::new(in_file);

    let mut out_file = File::create(&backup_path)?;

    for line in reader.lines() {
        let line = line?;
        writeln!(out_file, "{}", line)?;
    }

    println!("Backup created: {}", backup_path);
    log_action(&format!("Performed backup for '{}'", filename))?;
    Ok(())
}

// ✅ Restore file function
fn restore_file(filename: &str) -> io::Result<()> {
    let backup_path = format!("backup/{}.bak", filename);
    let filepath = format!("backup/{}", filename);

    if !Path::new(&backup_path).exists() {
        println!("Error: Backup file '{}' does not exist.", backup_path);
        return Ok(());
    }

    let in_file = File::open(&backup_path)?;
    let reader = BufReader::new(in_file);

    let mut out_file = File::create(&filepath)?;

    for line in reader.lines() {
        let line = line?;
        writeln!(out_file, "{}", line)?;
    }

    println!("File restored from: {}", backup_path);
    log_action(&format!("Performed restore for '{}'", filename))?;
    Ok(())
}

// ✅ Delete file function
fn delete_file(filename: &str) -> io::Result<()> {
    let filepath = format!("backup/{}", filename);

    if !Path::new(&filepath).exists() {
        println!("Error: File '{}' does not exist.", filename);
        return Ok(());
    }

    let mut confirm = String::new();
    println!("Are you sure you want to delete '{}'? (yes/no): ", filename);
    io::stdin().read_line(&mut confirm)?;
    let confirm = confirm.trim();

    if confirm.eq_ignore_ascii_case("yes") {
        fs::remove_file(&filepath)?;
        println!("File deleted: {}", filename);
        log_action(&format!("Deleted '{}'", filename))?;
    } else {
        println!("Delete cancelled.");
        log_action(&format!("Delete cancelled for '{}'", filename))?;
    }

    Ok(())
}

// ✅ Logging function with timestamp
fn log_action(action: &str) -> io::Result<()> {
    let mut log_file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("logfile.txt")?;

    // Convert SystemTimeError to fallback 0 if system time is before UNIX_EPOCH
    let timestamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(dur) => dur.as_secs(),
        Err(_) => 0,
    };

    writeln!(log_file, "[{}] {}", timestamp, action)?;
    Ok(())
}

// ✅ Simple filename validation to prevent path traversal
fn is_valid_filename(filename: &str) -> bool {
    !filename.contains("..") && !filename.contains('/') && !filename.contains('\\')
}

// ✅ Main function
fn main() -> io::Result<()> {
    println!("Please enter your file name: ");
    let mut filename = String::new();
    io::stdin().read_line(&mut filename)?;
    let filename = filename.trim();

    if !is_valid_filename(filename) {
        println!("Error: Invalid filename.");
        return Ok(());
    }

    println!("Please enter your command (backup, restore, delete): ");
    let mut command = String::new();
    io::stdin().read_line(&mut command)?;
    let command = command.trim().to_lowercase();

    match command.as_str() {
        "backup" => backup_file(filename)?,
        "restore" => restore_file(filename)?,
        "delete" => delete_file(filename)?,
        _ => println!("Unknown command"),
    }

    Ok(())
}
