//! # 017: CSV Processing (সিএসভি ফাইল প্রসেসিং)
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dependencies]
//! csv = "1.3"
//! serde = { version = "1.0", features = ["derive"] }
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Data engineering, ETL পাইপলাইন, মেশিন লার্নিং ডেটাসেট প্রিপারেশন এবং রিপোর্টিংয়ে CSV প্রচুর ব্যবহৃত হয়।
//! - হাই-থ্রুপুট স্ট্রিমিং রিডার দিয়ে গিগাবাইট সাইজের CSV ফাইল খুব কম মেমোরিতে প্রসেস করা যায়।

pub struct CsvRecord {
    pub transaction_id: u64,
    pub user_id: u64,
    pub amount_cents: i64,
}

pub fn parse_csv_stream(csv_content: &str) -> Vec<CsvRecord> {
    let mut records = Vec::new();
    let mut lines = csv_content.lines();
    
    // হেডার বাদ দেওয়া
    let _header = lines.next();

    for line in lines {
        let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        if parts.len() == 3 {
            if let (Ok(tx), Ok(user), Ok(amount)) = (
                parts[0].parse::<u64>(),
                parts[1].parse::<u64>(),
                parts[2].parse::<i64>(),
            ) {
                records.push(CsvRecord { transaction_id: tx, user_id: user, amount_cents: amount });
            }
        }
    }
    records
}

fn main() {
    let csv_data = "transaction_id,user_id,amount_cents\n1001,55,2500\n1002,56,-1200\n1003,55,900";
    let records = parse_csv_stream(csv_data);
    println!("Processed {} CSV records successfully.", records.len());
    let total: i64 = records.iter().map(|r| r.amount_cents).sum();
    println!("Total Transaction Sum: {} cents", total);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_csv_processing() {
        let data = "tx,user,amount\n1,10,500\n2,20,300";
        let recs = parse_csv_stream(data);
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].amount_cents, 500);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Streaming vs In-Memory: ১০ জিবির CSV ফাইলে কখনো `read_to_string` করবেন না;
//    `csv::ReaderBuilder::from_path` দিয়ে রো-বাই-রো স্ট্রিমিং রিড করুন যাতে মেমোরি কনস্ট্যান্ট $O(1)$ থাকে।
