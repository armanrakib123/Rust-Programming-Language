//! # 020: Modular Application Mini Project — Microservice Router, Middleware & Health-Check Suite
//!
//! এই চূড়ান্ত মিনি প্রজেক্টে আমরা Module System-এর সব ধারণা (`mod`, `pub`, `pub(crate)`, `pub use`,
//! `super`, `crate::`, Layered Architecture, Error Module, ও Prelude) একসাথে ব্যবহার করে একটি
//! **Modular HTTP Microservice Router & Health-Check Framework** তৈরি করব।
//!
//! ## Real-World Project Structure (Cargo Package-এ সাজানো থাকবে):
//! ```text
//! mini_web_framework/
//! ├── Cargo.toml
//! └── src/
//!     ├── lib.rs            <-- `pub use` re-exports + `prelude`
//!     ├── main.rs           <-- Thin binary entrypoint
//!     ├── error.rs          <-- Domain/HTTP Errors
//!     ├── router.rs         <-- Route matching & dispatch
//!     └── middleware/
//!         ├── mod.rs (বা middleware.rs)
//!         └── auth.rs       <-- Bearer token validation
//! ```

pub mod framework {
    /// ১. Error Module: কেন্দ্রীয় Error handling
    pub mod error {
        use std::fmt;

        #[derive(Debug, PartialEq)]
        pub enum ApiError {
            NotFound(String),
            Unauthorized,
            BadRequest(&'static str),
        }

        impl fmt::Display for ApiError {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    ApiError::NotFound(path) => write!(f, "404 Not Found: {}", path),
                    ApiError::Unauthorized => write!(f, "401 Unauthorized"),
                    ApiError::BadRequest(msg) => write!(f, "400 Bad Request: {}", msg),
                }
            }
        }
    }

    /// ২. HTTP Request & Response Models
    pub mod http {
        use std::collections::HashMap;

        #[derive(Debug)]
        pub struct Request {
            pub method: String,
            pub path: String,
            pub headers: HashMap<String, String>,
        }

        #[derive(Debug, PartialEq)]
        pub struct Response {
            pub status: u16,
            pub body: String,
        }

        impl Response {
            pub fn ok(body: impl Into<String>) -> Self {
                Self { status: 200, body: body.into() }
            }
        }
    }

    /// ৩. Middleware Module (`pub(crate)` internal helpers + public API)
    pub mod middleware {
        pub mod auth {
            use crate::framework::error::ApiError;
            use crate::framework::http::Request;

            // Internal secret check (শুধু crate-এর ভেতর দৃশ্যমান)
            pub(crate) fn is_valid_token(token: &str) -> bool {
                token == "Bearer faang-secret-2026"
            }

            pub fn require_auth(req: &Request) -> Result<(), ApiError> {
                match req.headers.get("Authorization") {
                    Some(val) if is_valid_token(val) => Ok(()),
                    _ => Err(ApiError::Unauthorized),
                }
            }
        }
    }

    /// ৪. Router Module: Request routing + Middleware execution
    pub mod router {
        use super::error::ApiError;
        use super::http::{Request, Response};
        use super::middleware::auth;
        use std::collections::HashMap;

        type Handler = fn(&Request) -> Result<Response, ApiError>;

        pub struct Router {
            routes: HashMap<(String, String), (bool, Handler)>, // (method, path) -> (auth_required, handler)
        }

        impl Router {
            pub fn new() -> Self {
                Self { routes: HashMap::new() }
            }

            pub fn add_route(&mut self, method: &str, path: &str, auth_required: bool, handler: Handler) {
                self.routes.insert(
                    (method.to_ascii_uppercase(), path.to_string()),
                    (auth_required, handler),
                );
            }

            pub fn dispatch(&self, req: &Request) -> Response {
                let key = (req.method.to_ascii_uppercase(), req.path.clone());
                let Some(&(auth_req, handler)) = self.routes.get(&key) else {
                    let err = ApiError::NotFound(req.path.clone());
                    return Response { status: 404, body: err.to_string() };
                };

                if auth_req {
                    if let Err(err) = auth::require_auth(req) {
                        return Response { status: 401, body: err.to_string() };
                    }
                }

                match handler(req) {
                    Ok(resp) => resp,
                    Err(err) => Response { status: 400, body: err.to_string() },
                }
            }
        }
    }

    /// ৫. Clean Re-exports & Prelude
    pub use error::ApiError;
    pub use http::{Request, Response};
    pub use router::Router;

    pub mod prelude {
        pub use super::{ApiError, Request, Response, Router};
    }
}

// Application Handlers (যেন `src/main.rs`-এ আছে)
use framework::prelude::*;
use std::collections::HashMap;

fn health_handler(_req: &Request) -> Result<Response, ApiError> {
    Ok(Response::ok(r#"{"status":"UP"}"#))
}

fn admin_metrics_handler(_req: &Request) -> Result<Response, ApiError> {
    Ok(Response::ok(r#"{"active_users":4200}"#))
}

fn main() {
    let mut app = Router::new();
    app.add_route("GET", "/health", false, health_handler);
    app.add_route("GET", "/admin/metrics", true, admin_metrics_handler);

    // ১. Public Health Check
    let req1 = Request {
        method: "get".into(),
        path: "/health".into(),
        headers: HashMap::new(),
    };
    println!("GET /health -> {:?}", app.dispatch(&req1));

    // ২. Unauthenticated Admin Request -> 401
    let req2 = Request {
        method: "GET".into(),
        path: "/admin/metrics".into(),
        headers: HashMap::new(),
    };
    println!("GET /admin/metrics (no auth) -> {:?}", app.dispatch(&req2));

    // ৩. Authenticated Admin Request -> 200
    let mut headers = HashMap::new();
    headers.insert("Authorization".into(), "Bearer faang-secret-2026".into());
    let req3 = Request {
        method: "GET".into(),
        path: "/admin/metrics".into(),
        headers,
    };
    println!("GET /admin/metrics (with auth) -> {:?}", app.dispatch(&req3));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_router() -> Router {
        let mut r = Router::new();
        r.add_route("GET", "/health", false, health_handler);
        r.add_route("GET", "/admin", true, admin_metrics_handler);
        r
    }

    #[test]
    fn test_router_dispatch_all_cases() {
        let router = setup_router();

        // 200 OK
        let ok_req = Request { method: "GET".into(), path: "/health".into(), headers: HashMap::new() };
        assert_eq!(router.dispatch(&ok_req).status, 200);

        // 401 Unauthorized
        let unauth = Request { method: "GET".into(), path: "/admin".into(), headers: HashMap::new() };
        assert_eq!(router.dispatch(&unauth).status, 401);

        // 200 Authorized
        let mut hdrs = HashMap::new();
        hdrs.insert("Authorization".into(), "Bearer faang-secret-2026".into());
        let auth = Request { method: "GET".into(), path: "/admin".into(), headers: hdrs };
        assert_eq!(router.dispatch(&auth).status, 200);

        // 404 Not Found
        let missing = Request { method: "GET".into(), path: "/unknown".into(), headers: HashMap::new() };
        assert_eq!(router.dispatch(&missing).status, 404);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. লক্ষ করুন কীভাবে `framework` module-টি internally error, http, middleware, router-এ বিভক্ত,
//    কিন্তু বাইরে থেকে `use framework::prelude::*;` দিয়ে সব clean flat API হিসেবে পাওয়া যাচ্ছে!
// 2. Production web frameworks (যেমন `axum`, `actix-web`) ঠিক এইভাবেই `Router`, `Request`, `Response`,
//    এবং `Middleware` লেয়ার আলাদা module/crate-এ সাজিয়ে `prelude`-র মাধ্যমে export করে।
// 3. `pub(crate) fn is_valid_token` বাইরে থেকে hidden থাকায় ভবিষ্যতে JWT বা OAuth2-তে বদলানো একদম সহজ।
