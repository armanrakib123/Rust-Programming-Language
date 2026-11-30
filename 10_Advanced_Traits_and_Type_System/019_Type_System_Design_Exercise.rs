//! # Type System Design Exercise: Sealed Trait & Compile-Time State Machine
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - অনেক সময় লাইব্রেরি অথর হিসেবে আপনি চান একটি Trait কেবল আপনার crate-এর নির্দিষ্ট
//!   type-গুলোই implement করুক (যেমন `DatabaseDriver` বা `ProtocolVersion`), বাইরের ইউজার
//!   যেন অসাবধানতাবশত নতুন implementation যোগ করে invariant ভাঙতে না পারে।
//! - এটিকেই **Sealed Trait Pattern** বলে!
//!
//! Core Concepts:
//! - Sealed Trait: একটি public trait যা একটি private module-এর `Sealed` supertrait-এর উপর নির্ভরশীল।
//! - Associated Types + Generic State Machine: একটি Order/Connection Lifecycle যেখানে
//!   Invalid transition compile-time-এ অসম্ভব!
//!
//! Time & Space Complexity:
//! - `O(0)` runtime overhead; state transitions compile-time-এ যাচাই হয়।

mod private {
    /// Private module-এর ভেতর থাকা `Sealed` trait বাইরের কোনো module/crate থেকে দেখা যায় না।
    pub trait Sealed {}
}

/// Public trait, কিন্তু `private::Sealed` supertrait থাকায় কেবল অনুমোদিত state type-গুলোই
/// এটি implement করতে পারবে।
pub trait ConnectionState: private::Sealed {
    const LABEL: &'static str;
}

pub struct Disconnected;
pub struct Authenticated {
    pub session_token: String,
}
pub struct Closed;

impl private::Sealed for Disconnected {}
impl private::Sealed for Authenticated {}
impl private::Sealed for Closed {}

impl ConnectionState for Disconnected {
    const LABEL: &'static str = "DISCONNECTED";
}
impl ConnectionState for Authenticated {
    const LABEL: &'static str = "AUTHENTICATED";
}
impl ConnectionState for Closed {
    const LABEL: &'static str = "CLOSED";
}

/// টাইপ-সেফ কানেকশন ক্লায়েন্ট
pub struct SecureClient<S: ConnectionState> {
    endpoint: String,
    state: S,
}

impl SecureClient<Disconnected> {
    pub fn connect(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            state: Disconnected,
        }
    }

    /// শুধুমাত্র `Disconnected` অবস্থায় `authenticate` করা যাবে!
    pub fn authenticate(
        self,
        api_key: &str,
    ) -> Result<SecureClient<Authenticated>, (Self, &'static str)> {
        if api_key.len() < 8 {
            return Err((self, "API key too short"));
        }
        Ok(SecureClient {
            endpoint: self.endpoint,
            state: Authenticated {
                session_token: format!("tok_{}", &api_key[..4]),
            },
        })
    }
}

impl SecureClient<Authenticated> {
    /// শুধুমাত্র `Authenticated` অবস্থায় `execute_query` কল করা যাবে!
    pub fn execute_query(&self, query: &str) -> String {
        format!(
            "[{} | token={}] Executing: {}",
            self.endpoint, self.state.session_token, query
        )
    }

    pub fn close(self) -> SecureClient<Closed> {
        SecureClient {
            endpoint: self.endpoint,
            state: Closed,
        }
    }
}

impl<S: ConnectionState> SecureClient<S> {
    pub fn current_state_label(&self) -> &'static str {
        S::LABEL
    }
}

fn main() {
    let client = SecureClient::connect("grpc://prod.internal:9000");
    println!("State: {}", client.current_state_label());

    let authed = client
        .authenticate("faang_secret_key")
        .expect("auth should succeed");
    println!("State: {}", authed.current_state_label());
    println!("{}", authed.execute_query("SELECT * FROM quotas"));

    let closed = authed.close();
    println!("State: {}", closed.current_state_label());
    // নিচের লাইনটি compile হবে না—closed client দিয়ে query চালানো অসম্ভব!
    // closed.execute_query("SELECT 1");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_transitions_and_error_recovery() {
        let client = SecureClient::connect("db://local");
        // ভুল key দিলে ownership ফেরত পাওয়া যায় যাতে পুনরায় চেষ্টা করা যায়!
        let (recovered_client, err) = client.authenticate("bad").err().unwrap();
        assert_eq!(err, "API key too short");
        assert_eq!(recovered_client.current_state_label(), "DISCONNECTED");

        let authed = recovered_client.authenticate("valid_key_123").ok().unwrap();
        assert!(authed.execute_query("PING").contains("tok_vali"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Error Recovery Pattern: `Result<Client<Next>, (Client<Current>, Error)>` রিটার্ন করলে
//    auth ব্যর্থ হলেও caller পুরোনো `Client<Disconnected>` ফিরে পায় retry করার জন্য!
// 2. Sealed Trait কেন ব্যবহার হয়? Semver compatibility রক্ষার জন্য—নতুন method যোগ করলে
//    কোনো downstream user-এর কোড break হয় না।
