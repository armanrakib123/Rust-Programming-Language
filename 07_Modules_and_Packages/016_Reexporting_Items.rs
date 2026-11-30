//! # 016: Re-exporting Items (`pub use` & Prelude Pattern)
//!
//! এই ফাইলে `pub use` ব্যবহার করে কীভাবে অভ্যন্তরীণ জটিল module structure-কে গোপন রেখে
//! ব্যবহারকারীর জন্য একটি পরিষ্কার, সহজ **Public API** ও **Prelude** তৈরি করা হয় তা দেখানো হয়েছে।
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ?
//! - আপনি কোড সাজাবেন আপনার convenience অনুযায়ী (যেমন `crate::storage::kv::rocksdb::Engine`),
//!   কিন্তু ব্যবহারকারীকে দেবেন সহজ path (`my_crate::Engine`)!
//! - পরবর্তীতে internal module structure refactor করলেও `pub use` ঠিক থাকলে কোনো Breaking Change হয় না।
//!
//! ## Core Concepts:
//! - `pub use internal::Item;`: Item-টিকে বর্তমান module-এর public member হিসেবে export করে।
//! - **Prelude Pattern**: `pub mod prelude { pub use ...; }` — খুব বেশি ব্যবহৃত traits/types একসাথে import করার জন্য (যেমন `tokio::prelude::*`, `std::io::prelude::*`)।

pub mod my_graphics_lib {
    // অভ্যন্তরীণ module structure গভীর ও সংগঠিত
    mod shapes {
        pub mod two_d {
            #[derive(Debug, PartialEq)]
            pub struct Circle {
                pub radius: f64,
            }
            impl Circle {
                pub fn area(&self) -> f64 {
                    std::f64::consts::PI * self.radius * self.radius
                }
            }
        }
    }

    mod colors {
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub enum Color {
            Red,
            Green,
            Blue,
        }
    }

    mod traits {
        pub trait Drawable {
            fn draw(&self) -> String;
        }
    }

    // Re-export (`pub use`): ব্যবহারকারীকে গভীর `shapes::two_d::Circle` জানতে হবে না!
    pub use colors::Color;
    pub use shapes::two_d::Circle;
    pub use traits::Drawable;

    impl Drawable for Circle {
        fn draw(&self) -> String {
            format!("Drawing Circle(r={})", self.radius)
        }
    }

    /// Prelude module: ব্যবহারকারী `use my_graphics_lib::prelude::*;` দিয়ে সব মূল জিনিস পাবে
    pub mod prelude {
        pub use super::{Circle, Color, Drawable};
    }
}

fn main() {
    // ১. Re-exported top-level path দিয়ে ব্যবহার (অনেক সহজ!)
    let c = my_graphics_lib::Circle { radius: 3.0 };
    let color = my_graphics_lib::Color::Blue;
    println!("Circle area: {:.2}, color: {:?}", c.area(), color);

    // ২. Prelude pattern ব্যবহার
    {
        use my_graphics_lib::prelude::*;
        let c2 = Circle { radius: 5.0 };
        println!("{}", c2.draw());
    }
}

#[cfg(test)]
mod tests {
    use super::my_graphics_lib::prelude::*;

    #[test]
    fn test_reexported_api_and_prelude() {
        let c = Circle { radius: 2.0 };
        assert_eq!(c.draw(), "Drawing Circle(r=2)");
        assert_eq!(Color::Red, Color::Red);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. `pub use` ব্যবহার করলে `cargo doc`-এও item-টি top-level-এ সুন্দরভাবে documentation সহ দেখায়,
//    ফলে নতুন ডেভেলপারদের crate বুঝতে সময় কম লাগে।
// 2. যখন কোনো dependency crate-এর type আপনার public API-তে return করেন (যেমন `bytes::Bytes` বা `chrono::DateTime`),
//    তখন `pub use bytes::Bytes;` করে re-export দিন! নাহলে caller-কে আপনার সাথে exact একই version-এর
//    crate নিজেদের `Cargo.toml`-এ যোগ করতে হবে।
// 3. `#[doc(inline)] pub use ...` দিয়ে re-exported item-এর docs সরাসরি current page-এ দেখানো যায়।
