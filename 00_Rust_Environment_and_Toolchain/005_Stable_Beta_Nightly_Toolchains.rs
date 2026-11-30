//! # 005: Stable, Beta, and Nightly Toolchains (স্টেবল, বিটা ও নাইটলি চ্যানেল)
//!
//! ## কেন এটি FAANG / Google-এ গুরুত্বপূর্ণ?
//! Rust প্রতি ৬ সপ্তাহে একটি নতুন release train প্রকাশ করে:
//! `Nightly` -> `Beta` (6 সপ্তাহ টেস্টিং) -> `Stable` (Production)।
//! কোন ফিচারটি প্রোডাকশনে নেওয়া নিরাপদ এবং কখন `#![feature(...)]` ঝুঁকিপূর্ণ, তা বোঝা জরুরি।
//!
//! ## Exact CLI Commands
//! ```bash
//! rustup toolchain install stable beta nightly
//! cargo +nightly build              # সাময়িকভাবে nightly ব্যবহার
//! cargo +beta test                  # আসন্ন release-এ কোড ভাঙবে কি না পরীক্ষা
//!
//! # Nightly-তে unstable feature গেট উদাহরণ (শুধু nightly-তে কম্পাইল হয়):
//! # #![feature(test)]
//! ```

/// Rust-এর তিনটি রিলিজ চ্যানেল।
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReleaseChannel {
    Stable,
    Beta,
    Nightly,
}

/// প্রোজেক্টের নীতিমালা অনুযায়ী নির্দিষ্ট ফিচার বা চ্যানেল অনুমোদিত কি না তা যাচাই করে।
#[derive(Debug)]
struct ToolchainPolicy {
    is_production_service: bool,
    requires_unstable_features: bool,
}

impl ToolchainPolicy {
    fn recommended_channel(&self) -> Result<ReleaseChannel, &'static str> {
        if self.is_production_service && self.requires_unstable_features {
            // Production-এ unstable `#![feature(...)]` ব্যবহার করা বড় অ্যান্টি-প্যাটার্ন
            return Err("Production services should not depend on Nightly-only unstable features!");
        }
        if self.requires_unstable_features {
            Ok(ReleaseChannel::Nightly)
        } else {
            Ok(ReleaseChannel::Stable)
        }
    }

    /// রিলিজ সাইকেল ব্যাখ্যা প্রদান করে।
    fn channel_description(channel: ReleaseChannel) -> &'static str {
        match channel {
            ReleaseChannel::Stable => "Guaranteed backward compatibility; standard for Production.",
            ReleaseChannel::Beta => "Release candidate for next Stable (6-week cycle); great for CI regression checks.",
            ReleaseChannel::Nightly => "Daily build with experimental `#![feature(...)]` flags; API may break.",
        }
    }
}

fn main() {
    let prod = ToolchainPolicy {
        is_production_service: true,
        requires_unstable_features: false,
    };
    let channel = prod.recommended_channel().expect("Valid policy");
    println!("Selected: {:?} -> {}", channel, ToolchainPolicy::channel_description(channel));

    // Beta-তে পরীক্ষা করার গুরুত্ব প্রিন্ট
    println!("Beta info: {}", ToolchainPolicy::channel_description(ReleaseChannel::Beta));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_production_rejects_unstable_nightly() {
        let policy = ToolchainPolicy {
            is_production_service: true,
            requires_unstable_features: true,
        };
        assert!(policy.recommended_channel().is_err());
    }

    #[test]
    fn test_rd_prototype_allows_nightly() {
        let policy = ToolchainPolicy {
            is_production_service: false,
            requires_unstable_features: true,
        };
        assert_eq!(policy.recommended_channel(), Ok(ReleaseChannel::Nightly));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Stability Guarantee ("Stability without Stagnation"): Rust 1.0 থেকে কোনো breaking
//    change ছাড়াই Edition সিস্টেমের (2015, 2018, 2021, 2024) মাধ্যমে ভাষা উন্নত হয়।
// 2. Best Practice: CI-তে `stable` এর পাশাপাশি একটি non-blocking `beta` ও `nightly`
//    ম্যাট্রিক্স জব রাখলে ভবিষ্যতের compiler আপগ্রেডের আগেই deprecation বা regression ধরা পড়ে।
// 3. `RUSTC_BOOTSTRAP=1` হ্যাক প্রোডাকশনে কখনোই ব্যবহার করা উচিত নয়, কারণ এটি compiler গ্যারান্টি ভাঙে।
