use chess_review::analysis;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn winning_chances_follow_the_lichess_curve() {
    assert!(close(analysis::winning_chances(0), 0.0));
    // 2 / (1 + e^(-0.00368208 * 300)) - 1
    assert!(close(
        analysis::winning_chances(300),
        0.502_251_001_876_696_8
    ));
    assert!(close(
        analysis::winning_chances(-300),
        -0.502_251_001_876_696_8
    ));
    assert!(analysis::winning_chances(100_000) <= 1.0);
    assert!(analysis::winning_chances(-100_000) >= -1.0);
}
