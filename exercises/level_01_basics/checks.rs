use super::*;

#[test]
fn sum_includes_both_ends() {
    assert_eq!(sum_to(0), 0);
    assert_eq!(sum_to(1), 1);
    assert_eq!(sum_to(10), 55);
    assert_eq!(sum_to(100), 5050);
}

#[test]
fn grades_change_at_75_and_90() {
    for (score, expected) in [
        (0, "C"),
        (74, "C"),
        (75, "B"),
        (89, "B"),
        (90, "A"),
        (100, "A"),
    ] {
        assert_eq!(grade(score), expected, "score = {score}");
    }
}
