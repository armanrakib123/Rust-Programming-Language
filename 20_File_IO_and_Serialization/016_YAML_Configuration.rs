//! # 016: YAML Configuration (ইয়ামল কনফিগারেশন প্রসেসিং)
//!
//! ## Cargo.toml Dependencies:
//! ```toml
//! [dependencies]
//! serde = { version = "1.0", features = ["derive"] }
//! serde_yaml = "0.9"
//! ```
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Kubernetes manifests, Docker Compose, CI/CD পাইপলাইন (GitHub Actions) সবই YAML ভিত্তিক।
//! - মাইক্রোসার্ভিস ডেপ্লয়মেন্ট কনফিগারেশন ভ্যালিডেশনের জন্য YAML হ্যান্ডলিং জানা প্রয়োজন।

#[derive(Debug, PartialEq)]
pub struct ServiceManifest {
    pub name: String,
    pub replicas: u32,
    pub image: String,
}

impl ServiceManifest {
    pub fn parse_simple_yaml(yaml: &str) -> Option<Self> {
        let mut name = None;
        let mut replicas = None;
        let mut image = None;

        for line in yaml.lines() {
            let trimmed = line.trim();
            if let Some((k, v)) = trimmed.split_once(':') {
                match k.trim() {
                    "name" => name = Some(v.trim().to_string()),
                    "replicas" => replicas = v.trim().parse::<u32>().ok(),
                    "image" => image = Some(v.trim().to_string()),
                    _ => {}
                }
            }
        }

        Some(Self {
            name: name?,
            replicas: replicas?,
            image: image?,
        })
    }
}

fn main() {
    let yaml = r#"
        name: user-auth-service
        replicas: 3
        image: gcr.io/google/auth:v1.2
    "#;

    if let Some(manifest) = ServiceManifest::parse_simple_yaml(yaml) {
        println!("Loaded Kubernetes Service: {:?}", manifest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yaml_manifest() {
        let y = "name: payment-svc\nreplicas: 5\nimage: app:latest";
        let m = ServiceManifest::parse_simple_yaml(y).unwrap();
        assert_eq!(m.replicas, 5);
        assert_eq!(m.name, "payment-svc");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. YAML Pitfalls: টাইপ কনভার্সন সমস্যা (যেমন কান্ট্রি কোড `NO` বুলিয়ান `false` হিসেবে পার্স হওয়া)।
//    তাই স্ট্রং টাইপিং ও স্পষ্ট কোটস ব্যবহার জরুরি।
