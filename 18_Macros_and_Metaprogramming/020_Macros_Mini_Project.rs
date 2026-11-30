//! # 020: Macros Mini Project — Compile-Time SQL-Like Query Builder & Strongly-Typed Model DSL
//!
//! ## প্রজেক্টের উদ্দেশ্য:
//! Declarative `macro_rules!`, Repetition, Fragment Specifiers, এবং Const Validation ব্যবহার করে
//! একটি expressive **Entity + Query DSL** তৈরি করা।

macro_rules! define_entity {
    (
        struct $name:ident {
            $( $field:ident : $ty:ty ),* $(,)?
        }
    ) => {
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            $( pub $field: $ty ),*
        }

        impl $name {
            pub const TABLE_NAME: &'static str = stringify!($name);
            pub const COLUMNS: &'static [&'static str] = &[ $( stringify!($field) ),* ];

            pub fn select_sql() -> String {
                format!("SELECT {} FROM {}", Self::COLUMNS.join(", "), Self::TABLE_NAME)
            }
        }
    };
}

macro_rules! where_clause {
    ( $( $col:ident = $val:expr )AND+ ) => {{
        let mut parts = Vec::new();
        $(
            parts.push(format!("{} = '{}'", stringify!($col), $val));
        )+
        format!("WHERE {}", parts.join(" AND "))
    }};
}

define_entity! {
    struct UserAccount {
        id: u64,
        email: String,
        role: String,
    }
}

fn main() {
    let user = UserAccount {
        id: 1,
        email: "dev@faang.dev".into(),
        role: "staff".into(),
    };
    let query = format!(
        "{} {};",
        UserAccount::select_sql(),
        where_clause!(id = user.id AND role = user.role)
    );
    println!("Generated Query: {}", query);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dsl_query_builder() {
        assert_eq!(UserAccount::select_sql(), "SELECT id, email, role FROM UserAccount");
        assert_eq!(
            where_clause!(id = 42 AND role = "admin"),
            "WHERE id = '42' AND role = 'admin'"
        );
    }
}

// === FAANG Interview Tips & Common Pitfalls ===
// 1. Production SQL-এ কখনো string interpolation দিয়ে user input বসাবেন না (SQL Injection!);
//    এখানে কেবল DSL concept দেখানো হয়েছে — real DB-তে `$1, $2` parameterized binding হবে।
