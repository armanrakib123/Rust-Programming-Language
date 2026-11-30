//! # Integration Tests in Rust
//! 
//! এই মডিউলে ইন্টিগ্রেশন টেস্টের কনসেপ্ট এবং ক্রাটেরিয়ার বাইরে `tests/` ডিরেক্টরিতে কীভাবে ব্ল্যাক-বক্স টেস্ট লিখতে হয় তা আলোচনা করা হয়েছে।
//!
//! ## Core Concepts:
//! 1. **`tests/` directory**: লাইব্রেরি ক্রটের রুটে `tests/` ফোল্ডারের ভেতরের ফাইলগুলো একেকটি পৃথক ক্রট হিসেবে কম্পাইল হয়।
//! 2. **Black-box testing**: ইন্টিগ্রেশন টেস্টগুলো বাইরের ইউজারের মতো পাবলিক এপিআই (Public API) ব্যবহার করে টেস্ট করে।
//! 3. কমন হেল্পার মডিউল ব্যবহারের জন্য `tests/common/mod.rs` প্যাটার্ন।
//!
//! (নোট: এটি একটি সেলফ-কন্টেইন্ড `.rs` ফাইল যা লাইব্রেরি স্ট্রাকচার এবং ইন্টিগ্রেশন টেস্টের কনসেপ্ট ডেমো করে।)

pub mod api {
    pub struct Server {
        port: u16,
    }

    impl Server {
        pub fn new(port: u16) -> Self {
            Self { port }
        }

        pub fn health_check(&self) -> &'html str {
            "OK"
        }

        pub fn port(&self) -> u16 {
            self.port
        }
    }
}

fn main() {
    println!("=== Integration Tests Demo ===");
    let server = api::Server::new(8080);
    println!("Server running on port {}, Health: {}", server.port(), server.health_check());
}

#[cfg(test)]
mod integration_simulation {
    use super::api::Server;

    #[test]
    fn simulate_integration_workflow() {
        // ইন্টিগ্রেশন টেস্টে পাবলিক এপিআই ব্যবহারের অনুকরণ
        let server = Server::new(3000);
        assert_eq!(server.port(), 3000);
        assert_eq!(server.health_check(), "OK");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Unit vs Integration**: ইউনিট টেস্টগুলো ইন্টারনাল লজিক ও ছোট ফাংশন যাচাই করে; ইন্টিগ্রেশন টেস্টগুলো এন্ড-টু-এন্ড বা মাল্টিপল কম্পোনেন্টের ইন্টারেকশন যাচাই করে।
// 2. **Shared Setup**: ইন্টিগ্রেশন টেস্টে কমন ডেটাসেট বা ডাটাবেজ মক করার জন্য হেল্পার মডিউল ব্যবহার করা উচিত যাতে ডুপ্লিকেশন না হয়।
