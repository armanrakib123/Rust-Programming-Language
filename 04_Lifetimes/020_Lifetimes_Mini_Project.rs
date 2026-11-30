//! # 020: Lifetimes Mini Project — Zero-Copy Key-Value Config & Query Parser
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! এখন পর্যন্ত শেখা সমস্ত Lifetime concepts (Struct lifetimes, Multiple lifetimes, Elision,
//! Iterator lifetimes, Split borrowing, ও Zero-copy slicing) একত্র করে একটি production-grade
//! **Zero-Copy HTTP Query & INI Config Parser** তৈরি করা।
//!
//! ## পারফরম্যান্স বৈশিষ্ট্য:
//! - ইনপুট `&'a str`-এর ওপর কাজ করে এবং কোনো `String` বা `Cow` ছাড়াই সব key-value ও header
//!   মূল buffer-এর slice হিসেবে রাখে।
//! - Time Complexity: Parse O(N), Lookup O(K) (যেখানে K = entry সংখ্যা)।
//! - Space Complexity: কেবল `Vec<Entry<'a>>` (string data zero-copy)।

/// একটি parsed entry যার lifetime মূল input buffer `'a`-এর সাথে বাঁধা।
#[derive(Debug, PartialEq, Eq)]
struct Entry<'a> {
    key: &'a str,
    value: &'a str,
}

/// Zero-copy Config Document।
struct ConfigDoc<'a> {
    source_name: &'a str,
    entries: Vec<Entry<'a>>,
}

impl<'a> ConfigDoc<'a> {
    /// লাইন-বাই-লাইন parse করে, `#` comment ও খালি লাইন বাদ দেয়।
    fn parse(source_name: &'a str, raw_text: &'a str) -> Result<Self, &'static str> {
        let mut entries = Vec::new();
        for line in raw_text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let (k, v) = trimmed
                .split_once('=')
                .ok_or("Syntax Error: Missing '=' in config line")?;
            let key = k.trim();
            let value = v.trim();
            if key.is_empty() {
                return Err("Syntax Error: Empty key found");
            }
            entries.push(Entry { key, value });
        }
        Ok(Self { source_name, entries })
    }

    /// Key দিয়ে value খোঁজা; return করা `&'a str` মূল input buffer-এর lifetime বহন করে।
    fn get(&self, key: &str) -> Option<&'a str> {
        self.entries
            .iter()
            .rev() // ডুপ্লিকেট key থাকলে শেষেরটি override হিসেবে নেবে
            .find(|e| e.key == key)
            .map(|e| e.value)
    }

    /// নির্দিষ্ট prefix-যুক্ত সব entry-র lazy zero-copy iterator ফেরত দেয়।
    fn filter_prefix<'p>(&'p self, prefix: &'p str) -> impl Iterator<Item = &'p Entry<'a>> + 'p {
        self.entries
            .iter()
            .filter(move |e| e.key.starts_with(prefix))
    }

    fn source(&self) -> &'a str {
        self.source_name
    }
}

fn main() {
    println!("=== 020: Lifetimes Mini Project (Zero-Copy Config Parser) ===");
    let raw_cfg = "\
# Production Server Config
server.host = 10.0.1.42
server.port = 8443
db.pool_size = 64
db.timeout_ms = 1500
server.port = 9090
";

    let doc = ConfigDoc::parse("prod.conf", raw_cfg).expect("Valid config");
    println!("Loaded source: {}", doc.source());
    println!("server.port (overridden): {:?}", doc.get("server.port"));
    println!("db.pool_size: {:?}", doc.get("db.pool_size"));

    println!("All `db.` entries:");
    for entry in doc.filter_prefix("db.") {
        println!("  {} -> {}", entry.key, entry.value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_and_override() {
        let text = "# comment\nhost = a\nhost = b\nport = 80";
        let doc = ConfigDoc::parse("test.ini", text).unwrap();
        assert_eq!(doc.get("host"), Some("b"));
        assert_eq!(doc.get("port"), Some("80"));
        assert_eq!(doc.get("missing"), None);
    }

    #[test]
    fn test_detached_lookup_lifetime() {
        let raw = String::from("mode = release");
        let mode_val: Option<&str>;
        {
            let doc = ConfigDoc::parse("mem", &raw).unwrap();
            mode_val = doc.get("mode");
        } // `doc` drop হলেও `mode_val` valid কারণ এটি `&'a str` (`raw`-এর lifetime)!
        assert_eq!(mode_val, Some("release"));
    }

    #[test]
    fn test_invalid_syntax_error() {
        assert_eq!(ConfigDoc::parse("bad", "no_equals_here").err(), Some("Syntax Error: Missing '=' in config line"));
        assert_eq!(ConfigDoc::parse("bad", " = value").err(), Some("Syntax Error: Empty key found"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. লক্ষ্য করুন `get(&self, key: &str) -> Option<&'a str>`-এ `key`-এর lifetime ও `self`-এর lifetime
//    return-এর সাথে বাঁধা নয়; কেবল `raw_text`-এর `'a` lifetime বাঁধা! এটিই ergonomic zero-copy API-এর রহস্য।
// 2. Real-world extension: HTTP header/query string parsing-এ `split_once` ব্যবহার করা `splitn(2, ...)`-এর
//    চেয়ে বেশি পরিষ্কার ও idiomatic (Rust 1.52+)।
