use notlok_core::release::newer;

#[test]
fn only_a_higher_release_counts_as_newer() {
    let release = |tag: &str| format!(r#"{{"tag_name":"{tag}","name":"Notlok"}}"#);
    assert_eq!(newer(&release("v3.1.0"), "3.0.0").as_deref(), Some("3.1.0"));
    assert_eq!(
        newer(&release("v3.0.10"), "3.0.9").as_deref(),
        Some("3.0.10")
    );
    assert_eq!(newer(&release("v3.0.0"), "3.0.0"), None);
    assert_eq!(newer(&release("v2.0.6"), "3.0.0"), None);
    assert_eq!(newer(&release("nightly"), "3.0.0"), None);
    assert_eq!(newer("not json", "3.0.0"), None);
}
