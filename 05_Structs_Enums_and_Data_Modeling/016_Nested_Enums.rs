//! # 016: Nested Enums & Deep Destructuring (নেস্টেড ইনাম ও গভীর ডিস্ট্রাকচারিং)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! বাস্তবিক Domain Modeling-এ (যেমন Cloud Infrastructure Events, Compilers, FinTech Orders,
//! বা Kubernetes Pod Lifecycle) একটি enum-এর ভেতর আরেকটি enum বা struct নেস্টেড থাকে।
//! Rust একক `match` expression-এর ভেতরেই একাধিক স্তরের নেস্টেড enum একবারে destructure করতে পারে!
//!
//! ## Core Concepts:
//! - **Multi-level Pattern Matching**: `Envelope::Network(NetEvent::PacketDropped { reason: DropReason::Timeout, .. })`
//!   এক লাইনেই গভীরের শর্ত যাচাই করে।
//! - **Granular Error Hierarchies**: বড় সিস্টেমে module-ভিত্তিক sub-error enum তৈরি করে root error enum-এ
//!   nest করা হয় (`#[from]` বা `impl From<SubErr> for RootErr`)।

#[derive(Debug, PartialEq)]
enum DropReason {
    Timeout,
    ChecksumMismatch,
    QueueFull,
}

#[derive(Debug, PartialEq)]
enum NetEvent {
    Connected { peer_ip: String },
    PacketDropped { bytes: usize, reason: DropReason },
}

#[derive(Debug, PartialEq)]
enum StorageEvent {
    DiskFull { mount: String },
    WriteOk { bytes: usize },
}

#[derive(Debug, PartialEq)]
enum SystemEvent {
    Network(NetEvent),
    Storage(StorageEvent),
}

/// ডিপ নেস্টেড ম্যাচিং: কোন ইভেন্টগুলোর জন্য PagerDuty alert পাঠাতে হবে তা নির্ণয় করে।
fn evaluate_alert(event: &SystemEvent) -> Option<String> {
    match event {
        SystemEvent::Network(NetEvent::PacketDropped {
            bytes,
            reason: DropReason::QueueFull,
        }) => Some(format!("CRITICAL: Network queue full, dropped {} bytes", bytes)),

        SystemEvent::Network(NetEvent::PacketDropped {
            reason: DropReason::Timeout | DropReason::ChecksumMismatch,
            ..
        }) => None, // Transient/recoverable, alert লাগবে না

        SystemEvent::Storage(StorageEvent::DiskFull { mount }) => {
            Some(format!("CRITICAL: Disk full on {}", mount))
        }

        SystemEvent::Network(NetEvent::Connected { .. })
        | SystemEvent::Storage(StorageEvent::WriteOk { .. }) => None,
    }
}

fn main() {
    println!("=== 016: Nested Enums ===");
    let events = [
        SystemEvent::Network(NetEvent::Connected {
            peer_ip: "10.0.0.5".into(),
        }),
        SystemEvent::Network(NetEvent::PacketDropped {
            bytes: 1500,
            reason: DropReason::Timeout,
        }),
        SystemEvent::Network(NetEvent::PacketDropped {
            bytes: 4096,
            reason: DropReason::QueueFull,
        }),
        SystemEvent::Storage(StorageEvent::DiskFull {
            mount: "/var/lib/pgdata".into(),
        }),
    ];

    for ev in &events {
        match evaluate_alert(ev) {
            Some(alert) => println!("[ALERT] {}", alert),
            None => println!("[INFO] Normal/Ignored event: {:?}", ev),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nested_matching() {
        let critical_net = SystemEvent::Network(NetEvent::PacketDropped {
            bytes: 512,
            reason: DropReason::QueueFull,
        });
        assert!(evaluate_alert(&critical_net).is_some());

        let transient = SystemEvent::Network(NetEvent::PacketDropped {
            bytes: 512,
            reason: DropReason::Timeout,
        });
        assert_eq!(evaluate_alert(&transient), None);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. নেস্টেড `match` এড়াতে এবং readability বাড়াতে সর্বদা single-level flattened patterns ব্যবহার করুন।
// 2. এখানে `match` expression-এ wildcard `_ => None` ব্যবহার না করে প্রতিটি harmless variant স্পষ্টভাবে
//    list করা হয়েছে—এতে ভবিষ্যতে নতুন কোনো critical variant যোগ করলে compiler মনে করিয়ে দেবে!
