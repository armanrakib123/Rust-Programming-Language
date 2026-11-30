//! # 010: Data Layout Optimization (AoS vs SoA — Array of Structs vs Struct of Arrays)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Game Engines (ECS), Analytics Databases (Columnar DB like Parquet/DuckDB/ClickHouse),
//!   এবং ML pipelines-এ **SoA (Struct of Arrays)** ব্যবহার করা হয়!
//! - ধরুন একটি `User` struct 128 bytes, কিন্তু আপনি শুধু সবার `age: u8` যোগ করতে চান:
//!   - **AoS (`Vec<User>`)**: প্রতিটি `age`-এর সাথে বাকি 127 অপ্রয়োজনীয় byte cache-এ টেনে আনতে হয়!
//!   - **SoA (`Users { ages: Vec<u8>, ... }`)**: এক cache line-এ ৬৪ জন user-এর `age` একসাথে লোড হয় + SIMD চলে!

/// Array of Structs (AoS)
pub struct ParticleAoS {
    pub x: f32,
    pub y: f32,
    pub metadata: [u8; 56], // ভারী metadata যা physics loop-এ লাগে না
}

/// Struct of Arrays (SoA) — Columnar Data Layout!
pub struct ParticlesSoA {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub metadata: Vec<[u8; 56]>,
}

impl ParticlesSoA {
    pub fn advance_x(&mut self, dx: f32) {
        // কেবল `x` array-র ওপর contiguous SIMD-friendly লুপ চলে — metadata cache দূষিত করে না!
        for x_val in &mut self.x {
            *x_val += dx;
        }
    }
}

fn main() {
    let mut soa = ParticlesSoA {
        x: vec![0.0, 1.0, 2.0],
        y: vec![5.0, 5.0, 5.0],
        metadata: vec![[0; 56]; 3],
    };
    soa.advance_x(1.5);
    println!("Updated SoA x coords: {:?}", soa.x);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_soa_advance() {
        let mut p = ParticlesSoA { x: vec![1.0, 2.0], y: vec![0.0, 0.0], metadata: vec![[0; 56]; 2] };
        p.advance_x(0.5);
        assert_eq!(p.x, vec![1.5, 2.5]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Hot/Cold Field Splitting: একটি struct-এ কিছু field প্রতি request-এ ব্যবহার হয় (Hot) আর কিছু
//    খুব কম ব্যবহার হয় (Cold — যেমন error_details)। Cold fields-কে `Box<ColdData>`-এ সরালে
//    hot struct ছোট হয়ে cache-এ অনেক বেশি আইটেম ধরে!
