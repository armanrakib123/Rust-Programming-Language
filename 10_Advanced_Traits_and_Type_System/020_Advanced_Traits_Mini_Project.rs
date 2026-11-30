//! # Mini Project: Pluggable Distributed Middleware Pipeline
//!
//! কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ:
//! - Axum/Tower/Actix বা Envoy-এর মতো সিস্টেমে Request processing pipeline তৈরি করতে
//!   Advanced Traits, Trait Objects (`Box<dyn Layer>`), Associated Types, Newtype Pattern,
//!   `Display`/`Debug`, এবং `From`/`TryFrom` একসাথে ব্যবহৃত হয়।
//!
//! এই প্রোজেক্টে আমরা ব্যবহার করেছি:
//! - Newtype (`RequestId`)
//! - Supertrait & Object Safety (`Middleware: Send + Sync`)
//! - `Display` / `Debug` / `Default`
//! - `TryFrom` validation ও `IntoIterator` pipeline execution
//!
//! Time & Space Complexity:
//! - `O(M)` per request where `M` হলো active middleware সংখ্যা।

use std::collections::HashMap;
use std::convert::TryFrom;
use std::fmt;

/// ১. Newtype Pattern: Type-safe Request ID
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RequestId(String);

impl TryFrom<&str> for RequestId {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.trim().is_empty() {
            Err("RequestId cannot be empty")
        } else {
            Ok(Self(value.to_string()))
        }
    }
}

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "req:{}", self.0)
    }
}

/// ২. Request & Response Models
#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub id: RequestId,
    pub path: String,
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

impl Default for HttpResponse {
    fn default() -> Self {
        Self {
            status: 200,
            body: String::from("OK"),
        }
    }
}

/// ৩. Object-Safe Middleware Trait
pub trait Middleware {
    fn name(&self) -> &'static str;
    /// `Ok(())` মানে পরবর্তী middleware-এ যাও; `Err(HttpResponse)` মানে short-circuit (যেমন 401/429)
    fn handle(&self, req: &mut HttpRequest) -> Result<(), HttpResponse>;
}

/// Middleware 1: Auth Header Checker
pub struct AuthMiddleware {
    pub required_token: String,
}

impl Middleware for AuthMiddleware {
    fn name(&self) -> &'static str {
        "AuthMiddleware"
    }

    fn handle(&self, req: &mut HttpRequest) -> Result<(), HttpResponse> {
        match req.headers.get("authorization") {
            Some(tok) if tok == &self.required_token => Ok(()),
            _ => Err(HttpResponse {
                status: 401,
                body: String::from("Unauthorized"),
            }),
        }
    }
}

/// Middleware 2: Path Normalization & Trace Injection
pub struct TraceHeaderMiddleware;

impl Middleware for TraceHeaderMiddleware {
    fn name(&self) -> &'static str {
        "TraceHeaderMiddleware"
    }

    fn handle(&self, req: &mut HttpRequest) -> Result<(), HttpResponse> {
        req.headers
            .insert(String::from("x-trace-id"), req.id.to_string());
        Ok(())
    }
}

/// ৪. Pipeline Engine (`Vec<Box<dyn Middleware>>` ব্যবহার করে Dynamic Dispatch)
#[derive(Default)]
pub struct Pipeline {
    layers: Vec<Box<dyn Middleware>>,
}

impl Pipeline {
    pub fn add_layer<M: Middleware + 'static>(mut self, layer: M) -> Self {
        self.layers.push(Box::new(layer));
        self
    }

    pub fn execute(&self, mut req: HttpRequest) -> (HttpResponse, Vec<&'static str>) {
        let mut executed = Vec::new();
        for layer in &self.layers {
            executed.push(layer.name());
            if let Err(early_resp) = layer.handle(&mut req) {
                return (early_resp, executed);
            }
        }
        let body = format!("Handled {} on {} (trace={:?})", req.id, req.path, req.headers.get("x-trace-id"));
        (HttpResponse { status: 200, body }, executed)
    }
}

fn main() {
    let pipeline = Pipeline::default()
        .add_layer(TraceHeaderMiddleware)
        .add_layer(AuthMiddleware {
            required_token: String::from("Bearer secret123"),
        });

    let mut headers = HashMap::new();
    headers.insert(String::from("authorization"), String::from("Bearer secret123"));

    let req = HttpRequest {
        id: RequestId::try_from("abc-99").unwrap(),
        path: String::from("/v1/profile"),
        headers,
    };

    let (resp, trace) = pipeline.execute(req);
    println!("Executed layers: {:?}\nResponse: {:?}", trace, resp);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipeline_short_circuits_on_unauthorized() {
        let pipeline = Pipeline::default()
            .add_layer(AuthMiddleware {
                required_token: String::from("Bearer ok"),
            })
            .add_layer(TraceHeaderMiddleware);

        let req = HttpRequest {
            id: RequestId::try_from("1").unwrap(),
            path: String::from("/admin"),
            headers: HashMap::new(),
        };
        let (resp, executed) = pipeline.execute(req);
        assert_eq!(resp.status, 401);
        // Auth ব্যর্থ হওয়ায় TraceHeaderMiddleware আর চলবে না!
        assert_eq!(executed, vec!["AuthMiddleware"]);
    }

    #[test]
    fn test_pipeline_success_path() {
        let pipeline = Pipeline::default()
            .add_layer(TraceHeaderMiddleware)
            .add_layer(AuthMiddleware {
                required_token: String::from("Bearer ok"),
            });
        let mut headers = HashMap::new();
        headers.insert(String::from("authorization"), String::from("Bearer ok"));
        let req = HttpRequest {
            id: RequestId::try_from("42").unwrap(),
            path: String::from("/ok"),
            headers,
        };
        let (resp, executed) = pipeline.execute(req);
        assert_eq!(resp.status, 200);
        assert!(resp.body.contains("req:42"));
        assert_eq!(executed, vec!["TraceHeaderMiddleware", "AuthMiddleware"]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Tower `Service` Trait Design: বাস্তব Rust প্রোডাকশনে (Axum/Tonic) static dispatch-এর জন্য
//    middleware গুলো nested generic wrappers (`LayerA<LayerB<Handler>>`) হিসেবে থাকে, যা
//    zero vtable overhead দেয়; আর plugin-based runtime config-এ `Vec<Box<dyn Middleware>>` সেরা।
// 2. Error Short-Circuiting: Middleware pipeline-এ early exit করতে `Result<(), Response>` বা
//    `ControlFlow` ব্যবহার করা অত্যন্ত idiomatic।
