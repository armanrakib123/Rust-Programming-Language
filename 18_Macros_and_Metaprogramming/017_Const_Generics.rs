//! # 017: Const Generics (`struct Matrix<T, const R: usize, const C: usize>`)
//!
//! ## কেন এটি FAANG ও Production-এর জন্য গুরুত্বপূর্ণ:
//! - Fixed-size Ring Buffers, Stack-allocated Matrices, Cryptography Blocks (`[u8; N]`),
//!   এবং Embedded/HFT-তে কোনো heap allocation ছাড়াই compile-time dimension checking পাওয়া যায়!

/// Compile-time dimension-checked Matrix — ভুল সাইজের দুটি matrix যোগ করলে compile error হবে!
#[derive(Debug, PartialEq)]
pub struct Matrix<const R: usize, const C: usize> {
    pub data: [[i32; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    pub fn zeros() -> Self {
        Self { data: [[0; C]; R] }
    }

    pub fn add(&self, other: &Self) -> Self {
        let mut out = Self::zeros();
        for r in 0..R {
            for c in 0..C {
                out.data[r][c] = self.data[r][c] + other.data[r][c];
            }
        }
        out
    }
}

/// Matrix Multiplication: `(R x K) * (K x C) -> (R x C)` — inner dimension `K` compile-time-এ মিলতেই হবে!
impl<const R: usize, const K: usize> Matrix<R, K> {
    pub fn mul<const C: usize>(&self, rhs: &Matrix<K, C>) -> Matrix<R, C> {
        let mut out = Matrix::<R, C>::zeros();
        for r in 0..R {
            for c in 0..C {
                let mut sum = 0;
                for k in 0..K {
                    sum += self.data[r][k] * rhs.data[k][c];
                }
                out.data[r][c] = sum;
            }
        }
        out
    }
}

fn main() {
    let a = Matrix { data: [[1, 2, 3], [4, 5, 6]] }; // 2x3
    let b = Matrix { data: [[7, 8], [9, 10], [11, 12]] }; // 3x2
    let prod = a.mul(&b); // 2x2
    println!("Matrix product (2x2): {:?}", prod);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_const_generic_matrix_mul() {
        let a = Matrix { data: [[1, 2], [3, 4]] };
        let b = Matrix { data: [[2, 0], [1, 2]] };
        assert_eq!(a.mul(&b).data, [[4, 4], [10, 8]]);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. C++ Template Metaprogramming-এর অনেক কাজ Rust-এ Const Generics দিয়ে অনেক পরিষ্কার ও
//    readable-ভাবে করা যায়, আর error messages-ও বুঝতে সহজ।
