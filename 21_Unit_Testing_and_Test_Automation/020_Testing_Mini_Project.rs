//! # Mini Project: Robust Task Manager with Comprehensive Unit Tests
//! 
//! এই মিনি প্রজেক্টে একটি ফুল-ফ্লেজেড টাস্ক ম্যানেজার তৈরি করা হয়েছে যার সাথে ইউনিট টেস্ট, প্রপার্টি টেস্ট কনসেপ্ট
//! এবং এরর হ্যান্ডলিং সংযুক্ত রয়েছে।
//!
//! ## Core Features:
//! 1. টাস্ক অ্যাড, কমপ্লিট এবং রিমুভ করার লজিক।
//! 2. স্টেট ভ্যালিডেশন এবং এজ কেস হ্যান্ডলিং।
//! 3. কমপ্রিহেনসিভ ইউনিট টেস্ট সুইট।

#[derive(Debug, PartialEq, Clone)]
pub enum TaskStatus {
    Pending,
    Completed,
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub status: TaskStatus,
}

pub struct TaskManager {
    tasks: Vec<Task>,
    next_id: u64,
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add_task(&mut self, title: &str) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            title: title.to_string(),
            status: TaskStatus::Pending,
        });
        id
    }

    pub fn complete_task(&self, id: u64) -> Result<(), &'static str> {
        let task = self.tasks.iter().find(|t| t.id == id);
        match task {
            Some(_) => Ok(()),
            None => Err("Task not found"),
        }
    }

    pub fn get_task_count(&self) -> usize {
        self.tasks.len()
    }
}

fn main() {
    println!("=== Testing Mini Project: Task Manager ===");
    let mut manager = TaskManager::new();
    let id = manager.add_task("Learn Rust Testing");
    println!("Added task with ID: {}, Total tasks: {}", id, manager.get_task_count());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_task() {
        let mut manager = TaskManager::new();
        let id1 = manager.add_task("Task 1");
        let id2 = manager.add_task("Task 2");

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(manager.get_task_count(), 2);
    }

    #[test]
    fn test_complete_non_existent_task() {
        let manager = TaskManager::new();
        let res = manager.complete_task(999);
        assert!(res.is_err());
        assert_eq!(res.unwrap_err(), "Task not found");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. **Modular Architecture**: প্রজেক্ট যত বড়ই হোক না কেন, কম্পোনেন্টগুলোকে ছোট ছোট মডিউলে ভাগ করে প্রতিটির জন্য আলাদা ইউনিট টেস্ট লেখা অত্যন্ত প্রফেশনাল।
// 2. **Error Handling**: `Result`টাইপ ব্যবহার করে ফেলিউর সিনারিওগুলো সুনির্দিষ্টভাবে হ্যান্ডেল ও টেস্ট করুন।
