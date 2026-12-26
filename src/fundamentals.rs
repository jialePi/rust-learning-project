/// Add two values whose sum fits in an `i32`.
///
/// # Panics
///
/// Panics on overflow in both debug and release builds. For arbitrary
/// inputs use [`i32::checked_add`] and handle `None` at the call site.
pub fn add(a: i32, b: i32) -> i32 {
    a.checked_add(b).expect("sum exceeds i32")
}

pub fn describe_score(score: i32) -> &'static str {
    if score >= 90 {
        "excellent"
    } else if score >= 60 {
        "pass"
    } else {
        "fail"
    }
}

pub fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(index) => &text[..index],
        None => text,
    }
}

/// Returns the factorial when it fits in a `u32`. Both 0! and 1! are 1.
pub fn checked_factorial(n: u32) -> Option<u32> {
    let mut product = 1_u32;
    for factor in 2..=n {
        product = product.checked_mul(factor)?;
    }
    Some(product)
}

/// Computes the factorial for inputs from 0 through 12.
///
/// # Panics
///
/// Panics for `n > 12` in both debug and release builds. Use
/// [`checked_factorial`] when the input may exceed this range.
pub fn factorial(n: u32) -> u32 {
    checked_factorial(n).expect("factorial exceeds u32")
}
