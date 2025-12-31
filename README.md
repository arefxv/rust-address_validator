# Ethereum Address Validator 🔐

A simple command-line tool to validate and analyze Ethereum addresses for suspicious patterns, built in Rust.

## Features

✅ Validates Ethereum address format  
✅ Detects suspicious patterns (dead, beef, 0000, etc.)  
✅ Risk scoring system (0-100)  
✅ Automatically saves high-risk addresses to file  
✅ Interactive CLI interface  

## Installation
```bash
git clone https://github.com/arefxv/rust-address_validator
cd address_validator
cargo build --release
```

## Usage
```bash
cargo run
```

Enter an Ethereum address to validate. Type 'q' to exit.

### Example
```
=== Blockchain Address Validator ===

Enter Ethereum address (or 'q' to exit): 
0xdead35Cc6634C0532925a3b844Bc9e7595f0beef

--- Validation Result ---
✅ Length: Valid (42 characters)
✅ Prefix: Valid (starts with 0x)
✅ Format: Valid (only hex characters)
⚠️  Warning: Contains 'dead' pattern
⚠️  Warning: Contains 'beef' pattern

📊 Risk Score: 80/100
🚨 HIGH RISK - Do not interact!
💾 Saved to flagged_addresses.txt
```

## Detected Patterns

- `dead` - Common honeypot pattern
- `beef` - Vanity address pattern
- `0000` - Repeated zeros
- `1111`, `2222`, etc. - Repeated digits
- `babe`, `cafe`, `face` - Vanity patterns
- Null address - Burn address

## Technologies

- **Rust** - Systems programming language
- **text_io** - User input handling

## Author

**Aref** - Blockchain Security Specialist at Secudity
