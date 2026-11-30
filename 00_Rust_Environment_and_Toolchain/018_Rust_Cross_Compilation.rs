//! # 018: Rust Cross-Compilation (রাস্ট ক্রস-কম্পাইলেশন)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! ডেভেলপাররা সাধারণত x86_64 macOS/Windows/Linux-এ কোড লেখে, কিন্তু তা ডিপ্লয় হয়
//! AWS Graviton (`aarch64-unknown-linux-gnu`), Alpine/Scratch Docker (`x86_64-unknown-linux-musl`),
//! বা WebAssembly (`wasm32-unknown-unknown`)-এ। Target Triple বোঝা অত্যন্ত জরুরি।
//!
//! ## Target Triple Format: `<arch>-<vendor>-<sys>-<abi>`
//! - `x86_64-unknown-linux-gnu`  : Standard Linux (dynamically linked glibc)
//! - `x86_64-unknown-linux-musl` : Static Linux binary (zero external libc dependency!)
//! - `aarch64-unknown-linux-gnu` : ARM64 সার্ভার (AWS Graviton / Raspberry Pi 64-bit)
//! - `x86_64-pc-windows-msvc`    : Windows MSVC
//!
//! ## Exact CLI Commands
//! ```bash
//! rustup target list --installed
//! rustup target add x86_64-unknown-linux-musl
//! cargo build --release --target x86_64-unknown-linux-musl
//!
//! # C ডিপেন্ডেন্সি (যেমন OpenSSL) থাকলে Docker-ভিত্তিক `cross` টুল ব্যবহার সবচেয়ে সহজ:
//! cargo install cross
//! cross build --release --target aarch64-unknown-linux-gnu
//! ```

/// Target Triple পার্স ও বিশ্লেষণ করার মডেল।
#[derive(Debug, PartialEq, Eq)]
struct TargetTriple<'a> {
    arch: &'a str,
    vendor: &'a str,
    os: &'a str,
    abi: Option<&'a str>,
}

impl<'a> TargetTriple<'a> {
    fn parse(raw: &'a str) -> Result<Self, &'static str> {
        let parts: Vec<&str> = raw.split('-').collect();
        if parts.len() < 3 || parts.len() > 4 {
            return Err("Invalid target triple format; expected <arch>-<vendor>-<os>[-<abi>]");
        }
        Ok(Self {
            arch: parts[0],
            vendor: parts[1],
            os: parts[2],
            abi: parts.get(3).copied(),
        })
    }

    /// স্ট্যাটিক Linux বাইনারি কি না যাচাই করে (`musl` সাধারণত static linking দেয়)।
    fn is_static_linux(&self) -> bool {
        self.os == "linux" && self.abi == Some("musl")
    }
}

/// Compile-time Conditional Compilation (`cfg!`) উদাহরণ।
fn current_platform_summary() -> String {
    format!(
        "os={}, arch={}, pointer_width={}-bit",
        std::env::consts::OS,
        std::env::consts::ARCH,
        usize::BITS
    )
}

fn main() {
    println!("Running on: {}", current_platform_summary());

    let targets = [
        "x86_64-unknown-linux-musl",
        "aarch64-unknown-linux-gnu",
        "wasm32-unknown-unknown",
    ];
    for t in targets {
        let parsed = TargetTriple::parse(t).unwrap();
        println!("{} -> {:?}, static_linux={}", t, parsed, parsed.is_static_linux());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_target_triple_parsing() {
        let musl = TargetTriple::parse("x86_64-unknown-linux-musl").unwrap();
        assert_eq!(musl.arch, "x86_64");
        assert!(musl.is_static_linux());

        let wasm = TargetTriple::parse("wasm32-unknown-unknown").unwrap();
        assert_eq!(wasm.abi, None);
        assert!(!wasm.is_static_linux());
    }

    #[test]
    fn test_invalid_triple_fails() {
        assert!(TargetTriple::parse("x86_64-linux").is_err());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Docker `FROM scratch`: `x86_64-unknown-linux-musl` + Pure Rust TLS (`rustls`, OpenSSL নয়)
//    ব্যবহার করলে মাত্র ৫-১০ MB-এর সম্পূর্ণ static Docker image তৈরি করা যায়।
// 2. Pitfall: C-ভিত্তিক crate (যেমন `openssl-sys`) থাকলে শুধু `rustup target add` যথেষ্ট নয়;
//    টার্গেট আর্কিটেকচারের C cross-linker (`aarch64-linux-gnu-gcc`) বা `cross` টুল লাগে।
// 3. `#[cfg(target_os = "linux")]`: প্ল্যাটফর্ম-নির্ভর কোড আলাদা করতে conditional compilation ব্যবহার করুন।
