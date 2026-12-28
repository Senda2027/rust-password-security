use rust_password_security::analyze;
#[test]
fn handles_unicode() {
    assert_eq!(analyze("áéí").length, 3);
}
