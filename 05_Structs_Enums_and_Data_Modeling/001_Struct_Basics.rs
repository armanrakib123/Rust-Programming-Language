//! # 001: Struct Basics (স্ট্রাক্ট-এর মূল ধারণা ও মেমোরি লেআউট)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! Rust-এ `struct` হলো Custom Data Type তৈরির প্রধান মাধ্যম। C++-এর মতোই Rust-এর `struct`-এ
//! কোনো hidden vtable pointer বা garbage collection header থাকে না—একটি `struct` মেমোরিতে কেবল
//! তার field-গুলোর সমষ্টি (zero-overhead abstraction)।
//!
//! ## Core Concepts:
//! - **3 ধরনের Struct**: Named-field (`struct User { ... }`), Tuple struct (`struct Point(f64, f64)`),
//!   এবং Unit-like struct (`struct Marker;`)।
//! - **Memory Layout**: Rust compiler default ভাবে (`#[repr(Rust)]`) memory alignment ও padding
//!   কমাতে field-গুলো reorder করতে পারে! C-compatible layout-এর জন্য `#[repr(C)]` ব্যবহৃত হয়।
//! - **Mutability**: Rust-এ পুরো struct instance `mut` হতে হয়; আলাদা কোনো field-কে `mut` ঘোষণা করা যায় না।

#[derive(Debug, Clone, PartialEq)]
struct ServerNode {
    id: u64,
    region: String,
    active: bool,
    cpu_cores: u16,
}

/// Struct-কে parameter হিসেবে borrow করা বনাম move করা:
/// এখানে `&ServerNode` নেওয়া হয়েছে যাতে caller মালিকানা না হারায়।
fn print_node_status(node: &ServerNode) {
    println!(
        "Node #{} [{}] | Cores: {} | Active: {}",
        node.id, node.region, node.cpu_cores, node.active
    );
}

/// Ownership নিয়ে struct-এর একটি mutable পরিবর্তিত সংস্করণ ফেরত দেওয়া (functional style)।
fn activate_node(mut node: ServerNode) -> ServerNode {
    node.active = true;
    node
}

fn main() {
    println!("=== 001: Struct Basics ===");

    // `let mut` দিলে পুরো struct-এর যেকোনো field পরিবর্তন করা যায়।
    let mut node1 = ServerNode {
        id: 101,
        region: String::from("us-central1"),
        active: false,
        cpu_cores: 32,
    };
    node1.cpu_cores = 64; // Field mutation
    print_node_status(&node1);

    let node1 = activate_node(node1); // Ownership move ও shadowing
    print_node_status(&node1);

    println!(
        "Memory size of ServerNode on stack: {} bytes",
        std::mem::size_of::<ServerNode>()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_struct_creation_and_activation() {
        let n = ServerNode {
            id: 1,
            region: String::from("asia-south1"),
            active: false,
            cpu_cores: 8,
        };
        let activated = activate_node(n);
        assert!(activated.active);
        assert_eq!(activated.id, 1);
    }

    #[test]
    fn test_struct_size_nonzero() {
        assert!(std::mem::size_of::<ServerNode>() >= 32);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Memory Alignment Optimization: `#[repr(Rust)]`-এ compiler padding কমাতে `bool` (1 byte) ও
//    `u16` (2 bytes)-কে `u64` (8 bytes)-এর পাশে একসাথে প্যাক করে। কিন্তু `#[repr(C)]` দিলে
//    declaration order বজায় থাকে (FFI-তে জরুরি, তবে padding বাড়তে পারে)।
// 2. যদি struct-এর কোনো field (যেমন `region: String`) move হয়ে যায় (`let r = node.region;`),
//    তবে partial move ঘটে—এরপর পুরো `node` আর ব্যবহার করা যাবে না, কিন্তু `node.id` (অন্য field) পড়া যাবে!
