//! # Topic: Loop Labels (লুপ লেবেল — `'label`)
//!
//! ## কেন এটি FAANG ও Production Engineering-এর জন্য গুরুত্বপূর্ণ:
//! - Nested loop (যেমন 2D matrix search, grid traversal, বা pair finding) থেকে
//!   কোনো অতিরিক্ত boolean flag (`found = true`) ছাড়াই সরাসরি বাইরের লুপ ভাঙতে
//!   Rust-এ `'label` ব্যবহার করা হয়।
//! - Rust 1.65+ থেকে এমনকি labeled block (`'block: { ... break 'block val; }`) ও সাপোর্ট করে!
//!
//! ## Core Concepts:
//! - Syntax: `'outer: for ... { 'inner: while ... { break 'outer; } }`
//! - Single quote (`'`) দিয়ে label শুরু হয় (lifetime syntax-এর মতো, তবে এটি loop label)।
//! - `break 'label value;` এবং `continue 'label;` উভয়ই সাপোর্টেড।

/// 2D Matrix-এ একটি target মান খুঁজে তার `(row, col)` অবস্থান বের করে।
pub fn search_matrix(matrix: &[&[i32]], target: i32) -> Option<(usize, usize)> {
    let mut result = None;

    // `'outer` লেবেল দিয়ে বাইরের লুপ চিহ্নিত করা হলো
    'outer: for (r, row) in matrix.iter().enumerate() {
        for (c, &val) in row.iter().enumerate() {
            if val == target {
                result = Some((r, c));
                // সরাসরি বাইরের লুপ ভেঙে বেরিয়ে আসছে — কোনো `found` flag দরকার নেই!
                break 'outer;
            }
        }
    }

    result
}

/// Outer `loop` থেকে সরাসরি `break 'outer value` ব্যবহার করে মান রিটার্ন করা।
pub fn find_first_divisible_pair(a: &[i32], b: &[i32], k: i32) -> Option<(i32, i32)> {
    if k == 0 {
        return None;
    }

    'search: loop {
        for &x in a {
            for &y in b {
                if (x + y) % k == 0 {
                    // সরাসরি বাইরের `loop` থেকে ভ্যালু রিটার্ন!
                    break 'search Some((x, y));
                }
            }
        }
        break 'search None;
    }
}

/// `'outer` লুপে `continue 'outer` ব্যবহার করে matrix-এর নির্দিষ্ট সারি skip করা।
pub fn count_rows_without_negative(matrix: &[&[i32]]) -> usize {
    let mut valid_rows = 0;

    'row_loop: for row in matrix {
        for &val in *row {
            if val < 0 {
                // এই row-তে নেগেটিভ সংখ্যা আছে, তাই সরাসরি পরের row-তে চলে যাই
                continue 'row_loop;
            }
        }
        valid_rows += 1;
    }

    valid_rows
}

fn main() {
    let grid: [&[i32]; 3] = [&[1, 2, 3], &[4, 5, 6], &[7, 8, 9]];
    println!("Search 5 in grid: {:?}", search_matrix(&grid, 5));

    let pair = find_first_divisible_pair(&[1, 4], &[3, 8], 5);
    println!("First pair divisible by 5: {:?}", pair);

    let mat: [&[i32]; 3] = [&[1, 2], &[3, -1], &[4, 5]];
    println!("Rows without negative: {}", count_rows_without_negative(&mat));

    // Labeled block (Rust 1.65+): জটিল initialization থেকে early break
    let config_port = 'cfg: {
        let env_port: Option<u16> = None;
        if let Some(p) = env_port {
            break 'cfg p;
        }
        8080 // default
    };
    println!("Configured port: {}", config_port);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_matrix() {
        let grid: [&[i32]; 2] = [&[10, 20], &[30, 40]];
        assert_eq!(search_matrix(&grid, 30), Some((1, 0)));
        assert_eq!(search_matrix(&grid, 99), None);
    }

    #[test]
    fn test_count_rows_without_negative() {
        let mat: [&[i32]; 3] = [&[1, 2], &[-5, 3], &[0, 9]];
        assert_eq!(count_rows_without_negative(&mat), 2);
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. No `goto` Chaos: C/C++-এর `goto`-র মতো arbitrary jump না দিয়ে Rust structured
//    loop labels দেয় — এটি কেবল enclosing loop বা block থেকে বের হতে বা continue করতে পারে।
// 2. Helper Function Alternative: কখনো কখনো labeled loop-এর বদলে ছোট একটি helper
//    ফাংশন লিখে `return` ব্যবহার করলে কোড আরও পঠনযোগ্য হয়।
// 3. Naming Convention: `'outer`, `'row_loop`, `'search`-এর মতো অর্থবহ লেবেল নাম দিন।
