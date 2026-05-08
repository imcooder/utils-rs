//! Run with: `cargo run --example mask_demo`

#[cfg(feature = "mask")]
fn main() {
    use bento_kit::mask;

    let pairs: &[(&str, String)] = &[
        ("phone     13812345678", mask::mask_phone("13812345678")),
        (
            "email     alice@example.com",
            mask::mask_email("alice@example.com"),
        ),
        (
            "id_card   110101199001011234",
            mask::mask_id_card("110101199001011234"),
        ),
        (
            "card      6225881234567890",
            mask::mask_bank_card("6225881234567890"),
        ),
        (
            "token     sk-1234567890abcdef",
            mask::mask_token("sk-1234567890abcdef"),
        ),
        ("name      张三丰", mask::mask_name("张三丰")),
        (
            "secret    vault:AES256:abcXYZ",
            mask::mask_secret(Some("vault:AES256:abcXYZ"), 3),
        ),
        ("secret    None", mask::mask_secret(None, 3)),
        (r#"secret    """#, mask::mask_secret(Some(""), 3)),
    ];

    for (label, masked) in pairs {
        println!("{label} -> {masked}");
    }
}

#[cfg(not(feature = "mask"))]
fn main() {
    eprintln!("Run with --features mask");
}
