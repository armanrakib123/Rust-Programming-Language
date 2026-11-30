//! # 013: `Sized` and `Unsize` Traits (`T: Sized` Default ও `?Sized`)
//!
//! ## Core Concepts:
//! - Rust-এ প্রতিটি generic parameter `<T>`-এর ওপর অদৃশ্যভাবে `T: Sized` bound থাকে!
//! - কোনো generic ফাংশনকে `str` বা `dyn Trait` গ্রহণ করতে হলে অবশ্যই `T: ?Sized` লিখতে হবে।
//! - **Unsize Coercion**: `[i32; 3]` -> `[i32]` এবং `Concrete` -> `dyn Trait` স্বয়ংক্রিয়ভাবে
//!   `Box<[i32; 3]>` থেকে `Box<[i32]>` বা `Arc<Concrete>` থেকে `Arc<dyn Trait>`-এ রূপান্তর হয়!

pub trait Job {
    fn run(&self) -> &'static str;
}

pub struct EmailJob;
impl Job for EmailJob {
    fn run(&self) -> &'static str {
        "Email sent"
    }
}

/// `?Sized` থাকায় এটি `&EmailJob` এবং `&dyn Job` উভয়েই নিতে পারে।
pub fn ptr_size_of_ref<T: ?Sized>(_r: &T) -> usize {
    std::mem::size_of::<&T>()
}

fn main() {
    let fixed: Box<[i32; 3]> = Box::new([1, 2, 3]);
    // Unsize coercion: Box<[i32; 3]> -> Box<[i32]> (no reallocation!)
    let slice_box: Box<[i32]> = fixed;
    println!("Unsized Box<[i32]>: {:?}", slice_box);

    let job_box: Box<dyn Job> = Box::new(EmailJob);
    println!("Job run: {}", job_box.run());
    println!("Thin ref bytes: {}, Fat ref bytes: {}", ptr_size_of_ref(&EmailJob), ptr_size_of_ref(job_box.as_ref()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unsize_coercion() {
        let arr: Box<[u8; 4]> = Box::new([1, 2, 3, 4]);
        let slice: Box<[u8]> = arr;
        assert_eq!(slice.len(), 4);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Custom Smart Pointer `MyBox<T>`-এ `dyn Trait` সাপোর্ট দিতে চাইলে nightly-তে `CoerceUnsized`
//    লাগে; তাই production-এ নিজের wrapper বানাতে না হলে `Box`/`Arc`/`Rc` ব্যবহার করাই শ্রেয়।
