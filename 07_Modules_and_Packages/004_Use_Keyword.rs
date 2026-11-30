//! # 004: The `use` Keyword (Idiomatic Imports, Aliasing `as`, Nested Paths & Glob `*`)
//!
//! এই ফাইলে `use` keyword-এর idiomatic ব্যবহার, নাম সংঘাত এড়াতে `as` aliasing, এবং nested imports দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - পরিষ্কার ও consistent `use` imports বড় টিমে Code Review দ্রুত করে।
//! - ভুলভাবে `use module::*` (glob import) ব্যবহার করলে name collision ও readability সমস্যা হয়।
//!
//! ## Idiomatic Rust Conventions:
//! - **Functions**: Parent module পর্যন্ত import করুন (`use std::io; io::stdin()`), যাতে বোঝা যায় ফাংশনটি বাইরে থেকে এসেছে।
//! - **Structs, Enums, Traits**: সরাসরি item পর্যন্ত import করুন (`use std::collections::HashMap;`)।
//! - **Name Collision**: `as` দিয়ে alias দিন (`use std::io::Result as IoResult;`)।

// Nested paths দিয়ে একসাথে একাধিক item import (Clean & compact)
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::{self, Display, Formatter};
use std::io::{self, Result as IoResult};

mod network {
    pub fn connect() -> &'static str {
        "Connected via TCP"
    }
}

mod database {
    pub fn connect() -> &'static str {
        "Connected to Postgres"
    }
}

// Functions-এর ক্ষেত্রে parent module import করাই idiomatic
use crate::database as db;
use crate::network as net;

struct ServiceStatus {
    name: &'static str,
    healthy: bool,
}

impl Display for ServiceStatus {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] healthy={}", self.name, self.healthy)
    }
}

/// Custom `IoResult` alias ব্যবহারের উদাহরণ
fn check_io_ready() -> IoResult<()> {
    let _sink = io::sink();
    Ok(())
}

fn main() {
    // ১. Structs সরাসরি ব্যবহার
    let mut map = HashMap::new();
    map.insert("latency", 12);
    let mut ordered = BTreeMap::new();
    ordered.insert(1, "first");
    let set: HashSet<i32> = [1, 2, 3].into_iter().collect();
    println!("Map: {:?}, BTree: {:?}, Set len: {}", map, ordered, set.len());

    // ২. Name collision এড়িয়ে `net::connect` ও `db::connect` ব্যবহার
    println!("{} | {}", net::connect(), db::connect());

    // ৩. Display trait ব্যবহার
    let status = ServiceStatus { name: "AuthAPI", healthy: true };
    println!("Status: {}", status);

    assert!(check_io_ready().is_ok());
}

#[cfg(test)]
mod tests {
    // টেস্ট মডিউলে glob import (`use super::*;`) ব্যবহার করা সম্পূর্ণ idiomatic!
    use super::*;

    #[test]
    fn test_service_status_display() {
        let s = ServiceStatus { name: "Billing", healthy: false };
        assert_eq!(s.to_string(), "[Billing] healthy=false");
    }

    #[test]
    fn test_aliased_connect_functions() {
        assert_eq!(net::connect(), "Connected via TCP");
        assert_eq!(db::connect(), "Connected to Postgres");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Glob import (`use foo::*;`) শুধু দুই জায়গায় গ্রহণযোগ্য: (ক) `#[cfg(test)] mod tests { use super::*; }`
//    এবং (খ) `prelude` modules। Production code-এ এটি avoid করুন।
// 2. `use std::fmt::Result;` এবং `use std::io::Result;` একসাথে import করলে collision হয়; তাই `fmt::Result`
//    ও `io::Result` অথবা `as IoResult` ব্যবহার করা Rust-এর standard idiom।
// 3. `use` scope-ভিত্তিক! একটি function বা module-এর ভেতরেও `use` লেখা যায়, তবে সাধারণত ফাইলের শীর্ষে লেখা হয়।
