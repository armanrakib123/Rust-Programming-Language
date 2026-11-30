//! # 004: Multiple Lifetimes (একাধিক স্বাধীন লাইফটাইম ব্যবহার)
//!
//! ## কেন এটি গুরুত্বপূর্ণ?
//! বাস্তব জগতের Data Pipeline বা Request Handler-এ একটি struct বা function প্রায়ই ভিন্ন ভিন্ন
//! মেয়াদের (যেমন: দীর্ঘস্থায়ী Configuration এবং স্বল্পস্থায়ী Request Buffer) দুটি reference ধরে রাখে।
//! যদি সবগুলোকে একই `'a` দেওয়া হয়, তবে অপ্রয়োজনীয় borrow conflict তৈরি হয়।
//!
//! ## Core Concepts:
//! - `'a` এবং `'b` দুটি আলাদা lifetime parameter ব্যবহার করলে compiler বুঝতে পারে এদের scope স্বাধীন।
//! - কেবল তখনই `'b: 'a` (outlives bound) দিতে হয় যখন `'b` অন্তত `'a` পর্যন্ত টিকে থাকা জরুরি।

/// একজন request-এর context যেখানে config দীর্ঘ সময় বাঁচে (`'cfg`), আর payload স্বল্প সময় (`'req`)।
struct RequestView<'cfg, 'req> {
    service_name: &'cfg str,
    payload: &'req str,
}

impl<'cfg, 'req> RequestView<'cfg, 'req> {
    /// কেবল `service_name` ফেরত দিচ্ছে, যার lifetime `'cfg` (স্বাধীন, `'req`-এর ওপর নির্ভরশীল নয়)।
    fn service(&self) -> &'cfg str {
        self.service_name
    }

    /// কেবল `payload` ফেরত দিচ্ছে, যার lifetime `'req`।
    fn body(&self) -> &'req str {
        self.payload
    }
}

/// প্রথম input-কে অগ্রাধিকার দিয়ে slice নির্বাচন: `'a` ও `'b` সম্পূর্ণ আলাদা।
/// যেহেতু return type `&'a str`, কেবল `primary` থেকেই ফেরত দেওয়া নিরাপদ (যদি না `'b: 'a` থাকে)।
fn select_primary<'a, 'b>(primary: &'a str, secondary_log: &'b str) -> &'a str {
    println!("[DEBUG log]: {}", secondary_log);
    primary
}

/// যখন দুটি ভিন্ন lifetime-এর মধ্যে যেকোনো একটি return হতে পারে, তখন `'b: 'a` bound দরকার হয়।
/// এর অর্থ: `'b` অন্তত `'a` পর্যন্ত বেঁচে থাকবে (`'b` outlives `'a`)।
fn choose_with_fallback<'a, 'b: 'a>(primary: Option<&'a str>, fallback: &'b str) -> &'a str {
    match primary {
        Some(p) => p,
        None => fallback, // `'b: 'a` থাকার কারণে `&'b str` স্বয়ংক্রিয়ভাবে `&'a str`-এ coerce হয়!
    }
}

fn main() {
    println!("=== 004: Multiple Lifetimes ===");
    let service = String::from("PaymentGateway-v2"); // দীর্ঘস্থায়ী (`'cfg`)

    let extracted_service: &str;
    {
        let temp_payload = String::from("{\"amount\": 500}"); // স্বল্পস্থায়ী (`'req`)
        let view = RequestView {
            service_name: &service,
            payload: &temp_payload,
        };
        println!("Handling payload: {}", view.body());
        // `view.service()` ফেরাচ্ছে `&'cfg str`, যা `temp_payload` মরে গেলেও টিকে থাকবে!
        extracted_service = view.service();
    }
    println!("Service name survived inner scope: {}", extracted_service);

    let fallback_static = "default_route";
    let dynamic_opt = Some("custom_route");
    println!("Chosen route: {}", choose_with_fallback(dynamic_opt, fallback_static));
    println!("Fallback route: {}", choose_with_fallback(None, fallback_static));

    let msg = select_primary("PrimaryData", "TemporaryTrace");
    println!("Selected: {}", msg);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_independent_lifetimes_in_struct() {
        let cfg = String::from("AuthService");
        let svc_ref: &str;
        {
            let req = String::from("token=xyz");
            let view = RequestView {
                service_name: &cfg,
                payload: &req,
            };
            assert_eq!(view.body(), "token=xyz");
            svc_ref = view.service();
        }
        assert_eq!(svc_ref, "AuthService");
    }

    #[test]
    fn test_outlives_bound() {
        let fallback = String::from("fallback");
        let inner_res;
        {
            let primary = String::from("primary");
            inner_res = choose_with_fallback(Some(&primary), &fallback);
            assert_eq!(inner_res, "primary");
        }
        assert_eq!(choose_with_fallback(None, &fallback), "fallback");
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. যখন কোনো struct-এ দুটি `&str` ফিল্ড থাকে, তখন প্রথমেই ভাবুন: "এদের lifetime কি এক হওয়ার
//    দরকার আছে?" যদি একটি config ও আরেকটি request-scoped হয়, তবে অবশ্যই `<'cfg, 'req>` আলাদা রাখুন।
// 2. `impl<'cfg, 'req> RequestView<'cfg, 'req>`-এ `&self`-এর lifetime (anonymous) আর `'cfg` আলাদা।
//    `fn service(&self) -> &'cfg str` লিখলে caller `view` drop হয়ে যাওয়ার পরও `&'cfg str` ধরে রাখতে পারে!
//    (কারণ `&self` নয়, `'cfg`-এর সাথে return lifetime বাঁধা)।
