//! # Topic: Control Flow Mini Project — Mini CLI Command & Rate-Limit Simulator
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! অধ্যায় ২-এর সমস্ত কনসেপ্ট (Operators, `if-else`, `loop`, `while`, `for`, `Range`,
//! `break`/`continue`, loop labels, `match`, match guards, `if let`, `let-else`, এবং
//! pattern matching) একসাথে একটি বাস্তবধর্মী production-style Mini Task & Rate-Limiter Engine-এ প্রয়োগ করা।

#[derive(Debug, PartialEq)]
pub enum Command {
    Add { key: String, value: i32 },
    Get { key: String },
    SumRange { start: i32, end: i32 },
    BatchProcess(Vec<i32>),
    Quit,
}

/// স্ট্রিং ইনপুট পার্স করে `Command` enum তৈরি করে (`let-else` ও `match` ব্যবহার করে)।
pub fn parse_command(line: &str) -> Result<Command, String> {
    let tokens: Vec<&str> = line.split_whitespace().collect();

    match tokens.as_slice() {
        ["QUIT"] | ["EXIT"] => Ok(Command::Quit),
        ["GET", key] => Ok(Command::Get {
            key: (*key).to_string(),
        }),
        ["ADD", key, raw_val] => {
            let Ok(value) = raw_val.parse::<i32>() else {
                return Err(format!("অবৈধ সংখ্যা: {}", raw_val));
            };
            Ok(Command::Add {
                key: (*key).to_string(),
                value,
            })
        }
        ["SUM", raw_start, raw_end] => {
            let (Ok(start), Ok(end)) = (raw_start.parse::<i32>(), raw_end.parse::<i32>()) else {
                return Err(String::from("SUM-এর জন্য দুইটি পূর্ণসংখ্যা প্রয়োজন"));
            };
            Ok(Command::SumRange { start, end })
        }
        ["BATCH", rest @ ..] if !rest.is_empty() => {
            let mut nums = Vec::new();
            for &tok in rest {
                if let Ok(n) = tok.parse::<i32>() {
                    nums.push(n);
                }
            }
            Ok(Command::BatchProcess(nums))
        }
        _ => Err(format!("অজানা বা অসম্পূর্ণ কমান্ড: '{}'", line)),
    }
}

/// ইন-মেমোরি কী-ভ্যালু স্টোর ও সিম্পল টোকেন-বাকেট রেট লিমিটারসহ ইঞ্জিন চালায়।
pub fn run_engine(script: &[&str], initial_tokens: u32) -> Vec<String> {
    let mut store: Vec<(String, i32)> = Vec::new();
    let mut tokens = initial_tokens;
    let mut logs = Vec::new();

    'event_loop: for (line_no, &raw) in script.iter().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // Rate limit check (Arithmetic + Logical guard)
        if tokens == 0 {
            logs.push(format!("[Line {}] RATE_LIMITED: কোনো টোকেন অবশিষ্ট নেই", line_no + 1));
            break 'event_loop;
        }
        tokens -= 1;

        let cmd = match parse_command(trimmed) {
            Ok(c) => c,
            Err(e) => {
                logs.push(format!("[Line {}] ERROR: {}", line_no + 1, e));
                continue;
            }
        };

        match cmd {
            Command::Quit => {
                logs.push(String::from("SHUTDOWN: ইঞ্জিন নিরাপদে বন্ধ হয়েছে।"));
                break 'event_loop;
            }
            Command::Add { key, value } => {
                // Key আগে থেকে থাকলে আপডেট, নাহলে পুশ
                let mut updated = false;
                for (k, v) in store.iter_mut() {
                    if *k == key {
                        *v = value;
                        updated = true;
                        break;
                    }
                }
                if !updated {
                    store.push((key.clone(), value));
                }
                logs.push(format!("OK: {} = {}", key, value));
            }
            Command::Get { key } => {
                let found = store.iter().find(|(k, _)| *k == key).map(|(_, v)| *v);
                if let Some(val) = found {
                    logs.push(format!("VAL({}) = {}", key, val));
                } else {
                    logs.push(format!("NOT_FOUND({})", key));
                }
            }
            Command::SumRange { start, end } if start <= end => {
                let total: i32 = (start..=end).sum();
                logs.push(format!("SUM({}..={}) = {}", start, end, total));
            }
            Command::SumRange { start, end } => {
                logs.push(format!("ERR: অবৈধ রেঞ্জ {} > {}", start, end));
            }
            Command::BatchProcess(nums) => {
                // Bitmask parity & positive filter demo
                let even_sum: i32 = nums.iter().filter(|&&x| x > 0 && (x & 1) == 0).sum();
                logs.push(format!("BATCH_EVEN_POSITIVE_SUM = {}", even_sum));
            }
        }
    }

    logs
}

fn main() {
    let script = [
        "# Mini engine script",
        "ADD cpu 85",
        "ADD mem 64",
        "GET cpu",
        "SUM 1 10",
        "BATCH 2 3 4 -6 10",
        "QUIT",
        "GET mem", // QUIT-এর পর আর চলবে না
    ];

    let output = run_engine(&script, 10);
    for line in output {
        println!("{}", line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_and_execute() {
        let script = ["ADD x 10", "GET x", "SUM 1 5", "QUIT"];
        let out = run_engine(&script, 5);
        assert_eq!(out[0], "OK: x = 10");
        assert_eq!(out[1], "VAL(x) = 10");
        assert_eq!(out[2], "SUM(1..=5) = 15");
        assert!(out[3].starts_with("SHUTDOWN"));
    }

    #[test]
    fn test_rate_limit_stops_loop() {
        let script = ["ADD a 1", "ADD b 2", "ADD c 3"];
        let out = run_engine(&script, 2);
        assert_eq!(out.len(), 3);
        assert!(out[2].contains("RATE_LIMITED"));
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. State Machine Cleanliness: Command pattern + `match` ব্যবহার করলে নতুন কমান্ড যোগ করা
//    সহজ হয় এবং compiler বলে দেয় কোথায় কোথায় হ্যান্ডেল করতে হবে।
// 2. Slice Matching on Tokens: `tokens.as_slice()`-এর ওপর `["ADD", key, val]` ম্যাচ করা
//    manual index checking (`tokens[0]`, `tokens[1]`)-এর চেয়ে অনেক নিরাপদ (zero panic risk)।
