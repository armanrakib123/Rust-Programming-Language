//! # 020: Data Modeling Mini Project — Distributed Task Scheduler Engine
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! এই মডিউলের সমস্ত কনসেপ্ট (Newtype IDs, Named Structs, Sum Types / Enums, Composition,
//! Pattern Matching, Option/Result Error Handling, এবং State Transitions) একত্র করে একটি
//! **In-Memory Distributed Task Scheduler Engine** তৈরি করা!
//!
//! ## আর্কিটেকচার:
//! - `TaskId(u64)`: Newtype pattern দিয়ে type-safe ID।
//! - `TaskSpec`: Immutable task metadata (Composition)।
//! - `TaskState`: Enum state machine (`Queued` -> `Running` -> `Completed` / `Failed` / `RetryWait`)।
//! - `Scheduler`: Task queue ও state transition validate করে (illegal state transitions অসম্ভব)।

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TaskId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Priority {
    Low = 1,
    Normal = 2,
    Critical = 3,
}

#[derive(Debug, Clone, PartialEq)]
struct TaskSpec {
    name: String,
    priority: Priority,
    max_retries: u32,
}

#[derive(Debug, Clone, PartialEq)]
enum TaskState {
    Queued { attempts: u32 },
    Running { worker_id: String, attempts: u32 },
    Completed { duration_ms: u64 },
    Failed { last_error: String, total_attempts: u32 },
}

#[derive(Debug, Clone, PartialEq)]
struct Task {
    id: TaskId,
    spec: TaskSpec,
    state: TaskState,
}

#[derive(Debug, PartialEq)]
enum SchedulerError {
    TaskNotFound(TaskId),
    InvalidTransition(&'static str),
}

struct Scheduler {
    next_id: u64,
    tasks: HashMap<TaskId, Task>,
}

impl Scheduler {
    fn new() -> Self {
        Self {
            next_id: 1,
            tasks: HashMap::new(),
        }
    }

    fn submit(&mut self, name: &str, priority: Priority, max_retries: u32) -> TaskId {
        let id = TaskId(self.next_id);
        self.next_id += 1;
        let task = Task {
            id,
            spec: TaskSpec {
                name: name.to_string(),
                priority,
                max_retries,
            },
            state: TaskState::Queued { attempts: 0 },
        };
        self.tasks.insert(id, task);
        id
    }

    /// সর্বোচ্চ Priority-যুক্ত Queued task-টিকে বেছে নিয়ে `Running` অবস্থায় নেয়।
    fn dispatch_next(&mut self, worker_id: &str) -> Option<TaskId> {
        let next_id = self
            .tasks
            .values()
            .filter(|t| matches!(t.state, TaskState::Queued { .. }))
            .max_by_key(|t| (t.spec.priority, std::cmp::Reverse(t.id.0)))
            .map(|t| t.id)?;

        if let Some(task) = self.tasks.get_mut(&next_id) {
            if let TaskState::Queued { attempts } = task.state {
                task.state = TaskState::Running {
                    worker_id: worker_id.to_string(),
                    attempts: attempts + 1,
                };
            }
        }
        Some(next_id)
    }

    fn complete(&mut self, id: TaskId, duration_ms: u64) -> Result<(), SchedulerError> {
        let task = self.tasks.get_mut(&id).ok_or(SchedulerError::TaskNotFound(id))?;
        match task.state {
            TaskState::Running { .. } => {
                task.state = TaskState::Completed { duration_ms };
                Ok(())
            }
            _ => Err(SchedulerError::InvalidTransition("Only Running task can complete")),
        }
    }

    fn report_failure(&mut self, id: TaskId, error: &str) -> Result<(), SchedulerError> {
        let task = self.tasks.get_mut(&id).ok_or(SchedulerError::TaskNotFound(id))?;
        match task.state {
            TaskState::Running { attempts, .. } => {
                if attempts <= task.spec.max_retries {
                    task.state = TaskState::Queued { attempts }; // Auto-requeue!
                } else {
                    task.state = TaskState::Failed {
                        last_error: error.to_string(),
                        total_attempts: attempts,
                    };
                }
                Ok(())
            }
            _ => Err(SchedulerError::InvalidTransition("Only Running task can fail")),
        }
    }

    fn get_state(&self, id: TaskId) -> Option<&TaskState> {
        self.tasks.get(&id).map(|t| &t.state)
    }
}

fn main() {
    println!("=== 020: Data Modeling Mini Project (Task Scheduler) ===");
    let mut sched = Scheduler::new();

    let t1 = sched.submit("generate_invoice", Priority::Normal, 1);
    let t2 = sched.submit("fraud_check", Priority::Critical, 1);

    // Critical priority থাকার কারণে t2 আগে dispatch হবে!
    let first_dispatched = sched.dispatch_next("worker-us-1").unwrap();
    println!("Dispatched first: {:?} (expected {:?})", first_dispatched, t2);

    sched.report_failure(t2, "Transient DB timeout").unwrap();
    println!("After 1st failure (auto-requeued): {:?}", sched.get_state(t2));

    let retry_dispatched = sched.dispatch_next("worker-us-2").unwrap();
    assert_eq!(retry_dispatched, t2);
    sched.complete(t2, 42).unwrap();
    println!("t2 final state: {:?}", sched.get_state(t2));

    let third = sched.dispatch_next("worker-us-1").unwrap();
    assert_eq!(third, t1);
    sched.complete(t1, 120).unwrap();
    println!("t1 final state: {:?}", sched.get_state(t1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_priority_dispatch_and_retry_exhaustion() {
        let mut s = Scheduler::new();
        let low = s.submit("cleanup", Priority::Low, 0);
        let crit = s.submit("security_scan", Priority::Critical, 1);

        assert_eq!(s.dispatch_next("w1"), Some(crit));
        s.report_failure(crit, "err1").unwrap(); // attempt 1 <= max_retries 1 -> Requeued
        assert!(matches!(s.get_state(crit), Some(TaskState::Queued { attempts: 1 })));

        assert_eq!(s.dispatch_next("w1"), Some(crit));
        s.report_failure(crit, "err2").unwrap(); // attempt 2 > max_retries 1 -> Failed
        assert!(matches!(s.get_state(crit), Some(TaskState::Failed { total_attempts: 2, .. })));

        assert_eq!(s.dispatch_next("w2"), Some(low));
        assert_eq!(
            s.complete(low, 15),
            Ok(())
        );
    }

    #[test]
    fn test_invalid_transition_rejected() {
        let mut s = Scheduler::new();
        let id = s.submit("job", Priority::Normal, 0);
        assert_eq!(
            s.complete(id, 10),
            Err(SchedulerError::InvalidTransition("Only Running task can complete"))
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. লক্ষ্য করুন `Scheduler` কখনোই এমন অবস্থায় যেতে পারবে না যেখানে একটি `Completed` টাস্কে
//    `worker_id` বা `last_error` ঝুলে থাকে—কারণ `TaskState` enum প্রতি ধাপে পুরনো state-কে প্রতিস্থাপন করে।
// 2. Production scale-এ `dispatch_next` O(N) scan-এর বদলে `BinaryHeap` (Priority Queue) ব্যবহার করলে
//    O(log N) সময়ে পরবর্তী task পাওয়া যায়।
