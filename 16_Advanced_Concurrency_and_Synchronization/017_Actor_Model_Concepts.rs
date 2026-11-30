//! # 017: Actor Model Concepts (অ্যাক্টর মডেল কনসেপ্টস)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Shared `Arc<Mutex<T>>`-এর জটিলতা (deadlocks, lock contention) এড়িয়ে scalable state
//!   পরিচালনা করতে WhatsApp (Erlang), Discord (Elixir/Rust), ও Cloudflare Workers-এ Actor Model ব্যবহৃত হয়।
//!
//! ## Core Concepts:
//! - প্রতিটি **Actor** নিজের private state একা মালিকানায় রাখে (কোনো Mutex লাগে না!)।
//! - যোগাযোগ হয় কেবল **Asynchronous/Channel Message Passing**-এর মাধ্যমে।
//! - "Do not communicate by sharing memory; instead, share memory by communicating."

use std::sync::mpsc;
use std::thread;

/// Actor-কে পাঠানো যায় এমন Message ও Reply channel (`oneshot` pattern using `sync_channel(1)`).
pub enum AccountMsg {
    Deposit(i64),
    Withdraw {
        amount: i64,
        reply: mpsc::SyncSender<bool>,
    },
    GetBalance {
        reply: mpsc::SyncSender<i64>,
    },
    Shutdown,
}

/// Actor Handle: বাইরের কোড শুধু এই handle দিয়ে মেসেজ পাঠায়।
#[derive(Clone)]
pub struct AccountActorHandle {
    tx: mpsc::Sender<AccountMsg>,
}

impl AccountActorHandle {
    pub fn spawn(initial_balance: i64) -> (Self, thread::JoinHandle<()>) {
        let (tx, rx) = mpsc::channel::<AccountMsg>();
        let handle = thread::spawn(move || {
            let mut balance = initial_balance; // Private owned state — কোনো Mutex দরকার নেই!
            while let Ok(msg) = rx.recv() {
                match msg {
                    AccountMsg::Deposit(amt) => balance += amt,
                    AccountMsg::Withdraw { amount, reply } => {
                        if balance >= amount {
                            balance -= amount;
                            let _ = reply.send(true);
                        } else {
                            let _ = reply.send(false);
                        }
                    }
                    AccountMsg::GetBalance { reply } => {
                        let _ = reply.send(balance);
                    }
                    AccountMsg::Shutdown => break,
                }
            }
        });
        (Self { tx }, handle)
    }

    pub fn deposit(&self, amount: i64) {
        let _ = self.tx.send(AccountMsg::Deposit(amount));
    }

    pub fn withdraw(&self, amount: i64) -> bool {
        let (rtx, rrx) = mpsc::sync_channel(1);
        let _ = self.tx.send(AccountMsg::Withdraw { amount, reply: rtx });
        rrx.recv().unwrap_or(false)
    }

    pub fn balance(&self) -> i64 {
        let (rtx, rrx) = mpsc::sync_channel(1);
        let _ = self.tx.send(AccountMsg::GetBalance { reply: rtx });
        rrx.recv().unwrap_or(0)
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(AccountMsg::Shutdown);
    }
}

fn main() {
    let (actor, join) = AccountActorHandle::spawn(100);
    actor.deposit(50);
    println!("Withdraw 120 ok? {}", actor.withdraw(120));
    println!("Withdraw 100 ok? {}", actor.withdraw(100));
    println!("Final balance: {}", actor.balance());
    actor.shutdown();
    join.join().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_actor_concurrent_clients() {
        let (actor, join) = AccountActorHandle::spawn(0);
        let threads: Vec<_> = (0..5)
            .map(|_| {
                let a = actor.clone();
                thread::spawn(move || {
                    for _ in 0..20 {
                        a.deposit(10);
                    }
                })
            })
            .collect();

        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(actor.balance(), 1000);
        actor.shutdown();
        join.join().unwrap();
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Actor Model-এ unbounded mailbox ব্যবহার করলে slow actor-এর পেছনে মেমোরি জমে OOM হতে পারে;
//    production-এ সবসময় bounded channel (`sync_channel` / `tokio::sync::mpsc::channel(N)`) ব্যবহার করুন।
