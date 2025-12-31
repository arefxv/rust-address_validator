use std::fs::OpenOptions;
use std::io::Write;
use text_io::read;

fn main() {
    println!("=== Blockchain Address Validator ===\n");

    loop {
        println!("Enter Ethereum address (or 'q' to exit): ");
        let address: String = read!();

        if address == "q" || address == "Q" {
            println!("Goodbye!");
            break;
        }

        let risk_score = validate_address(&address);

        if risk_score >= 50 {
            save_flagged_address(&address, risk_score);
        }
        println!("\n---\n");
    }
}

fn validate_address(address: &str) -> i32 {
    println!("\n--- Validation Result ---");

    if address.len() != 42 {
        println!("Invalid Length. {} (should be 42)", address.len());
        return 0;
    }

    println!("Length: Valid (42 characters)");

    if !address.starts_with("0x") {
        println!("Invalid. Doesn't start with 0x");
        return 0;
    }

    println!("Prefix: Valid (starts with 0x");

    let hex_part = &address[2..];
    if !hex_part.chars().all(|c| c.is_ascii_hexdigit()) {
        println!("Contains Invalid Characters!");
        return 0;
    }

    println!("Format: Valid (only hex characters)");

    let lower = address.to_lowercase();
    let mut risk_score = 0;

    if lower.contains("dead") {
        println!("⚠️  Warning: Contains 'dead' pattern");
        risk_score += 50;
    }

    if lower.contains("beef") {
        println!("⚠️  Warning: Contains 'beef' pattern");
        risk_score += 30;
    }

    if lower.contains("0000") {
        println!("⚠️  Warning: Contains repeated zeros");
        risk_score += 20;
    }

    println!("\n📊 Risk Score: {}/100", risk_score);

    if risk_score >= 50 {
        println!("🚨 HIGH RISK - Do not interact!");
    } else if risk_score >= 20 {
        println!("⚠️  MEDIUM RISK - Proceed with caution");
    } else {
        println!("✅ LOW RISK");
    }

    risk_score
}

fn save_flagged_address(address: &str, risk_score: i32) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("flagged_addresses.txt")
        .expect("could not open file");

    let line = format!("{} - Risk Score: {}\n", address, risk_score);
    file.write_all(line.as_bytes()).expect("could not write to file");

    println!("Saved to flagged_addresses.txt");
}
