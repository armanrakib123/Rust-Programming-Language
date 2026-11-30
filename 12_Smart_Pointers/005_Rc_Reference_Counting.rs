//! # 005: Rc Reference Counting Internals (`RcBox`, `strong_count`, `weak_count`, `make_mut`)
//!
//! `Rc<T>` কীভাবে মেমরিতে Strong ও Weak রেফারেন্স কাউন্ট সংরক্ষণ করে এবং কখন `T` drop হয় বনাম
//! কখন Heap allocation নিজে free হয়—তা এই ফাইলে বিস্তারিত দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG/Google/Production-এর জন্য গুরুত্বপূর্ণ?
//! - `Rc::try_unwrap`, `Rc::get_mut`, এবং `Rc::make_mut` (Copy-on-Write) ব্যবহার করে অপ্রয়োজনীয় allocation এড়ানো যায়।
//! - Strong বনাম Weak count-এর পার্থক্য বোঝা মেমরি লিক রোধে জরুরি।
//!
//! ## Memory Layout:
//! Heap-এ `RcBox<T>` থাকে: `{ strong: Cell<usize>, weak: Cell<usize>, value: T }`।
//! Stack-এ প্রতিটি `Rc<T>` কেবল `NonNull<RcBox<T>>` রাখে (8 bytes)।

use std::rc::Rc;

/// `Rc::get_mut` ও `Rc::make_mut` (Copy-on-Write) ব্যবহার করে অপ্টিমাইজড আপডেট।
fn append_tag_cow(rc_vec: &mut Rc<Vec<String>>, tag: &str) {
    // যদি strong_count == 1 এবং weak_count == 0 হয়, তবে কোনো clone ছাড়াই সরাসরি মিউটেট করবে!
    // নাহলে ভেতরের Vec-কে clone করে নতুন Rc তৈরি করবে।
    let vec_mut = Rc::make_mut(rc_vec);
    vec_mut.push(tag.to_string());
}

fn main() {
    let mut tags_a = Rc::new(vec!["rust".to_string()]);
    println!(
        "শুরুতে strong={}, weak={}",
        Rc::strong_count(&tags_a),
        Rc::weak_count(&tags_a)
    );

    // যখন শুধু একটি মালিক, তখন `Rc::get_mut` Some(&mut T) দেয়
    if let Some(v) = Rc::get_mut(&mut tags_a) {
        v.push("systems".to_string());
    }
    println!("get_mut-এর পর tags_a: {:?}", tags_a);

    // এখন আরেকটি মালিক তৈরি করা হলো
    let tags_b = Rc::clone(&tags_a);
    assert!(Rc::get_mut(&mut tags_a).is_none()); // একাধিক মালিক থাকায় get_mut None দেয়!

    // Weak রেফারেন্স যুক্ত করলে weak_count বাড়ে, কিন্তু strong_count বাড়ে না
    let weak_ref = Rc::downgrade(&tags_a);
    println!(
        "ক্লোন ও downgrade-এর পর -> strong={}, weak={}",
        Rc::strong_count(&tags_a),
        Rc::weak_count(&tags_a)
    );

    // Copy-on-Write: tags_a একা হয়ে নতুন কপি নেবে, tags_b অপরিবর্তিত থাকবে
    append_tag_cow(&mut tags_a, "faang");
    println!("CoW-এর পর tags_a: {:?}, tags_b: {:?}", tags_a, tags_b);
    println!(
        "CoW-এর পর tags_b strong={}, weak={}",
        Rc::strong_count(&tags_b),
        Rc::weak_count(&tags_b)
    );

    // `Rc::try_unwrap`: যদি strong_count == 1 হয়, তবে Heap থেকে T বের করে নিয়ে আসে
    drop(weak_ref);
    match Rc::try_unwrap(tags_b) {
        Ok(owned_vec) => println!("try_unwrap সফল, owned vec: {:?}", owned_vec),
        Err(still_rc) => println!("try_unwrap ব্যর্থ, count: {}", Rc::strong_count(&still_rc)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_mut_avoids_clone_when_unique() {
        let mut data = Rc::new(vec![1, 2]);
        let ptr_before = Rc::as_ptr(&data);

        Rc::make_mut(&mut data).push(3);
        let ptr_after = Rc::as_ptr(&data);

        // ইউনিক মালিক হওয়ায় একই Heap address-এই পরিবর্তন হয়েছে
        assert_eq!(ptr_before, ptr_after);
        assert_eq!(*data, vec![1, 2, 3]);
    }

    #[test]
    fn test_make_mut_clones_when_shared() {
        let mut data1 = Rc::new(vec![1, 2]);
        let data2 = Rc::clone(&data1);

        Rc::make_mut(&mut data1).push(3);
        assert!(!Rc::ptr_eq(&data1, &data2));
        assert_eq!(*data1, vec![1, 2, 3]);
        assert_eq!(*data2, vec![1, 2]);
    }

    #[test]
    fn test_get_mut_blocked_by_weak_ref() {
        let mut data = Rc::new(100);
        let _weak = Rc::downgrade(&data);
        // Weak রেফারেন্স থাকাকালীন get_mut None রিটার্ন করে (যাতে weak upgrade race বা ড্যাংলিং না হয়)
        assert!(Rc::get_mut(&mut data).is_none());
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// ১. একটি মজার ডিটেইল: `Rc::new` করলে ভেতরের `weak` counter আসলে `1` থেকে শুরু হয় (সব strong ref মিলে ১টি implicit weak ধরে রাখে),
//    তবে `Rc::weak_count()` API-টি আসল user-created weak pointer সংখ্যা দেখায়।
// ২. Strong count 0 হলে `T` drop হয়, কিন্তু `RcBox` মেমরি free হয় যখন weak count-ও 0 হয়!
//    তাই huge struct-এ অনেক `Weak` দীর্ঘদিন ধরে রাখলে কিছু Heap bytes আটকে থাকতে পারে।
