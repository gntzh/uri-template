use uri_template::uri_template;

#[test]
fn test_positives() {
    let _ = uri_template!("hello世界");
    let _ = uri_template!("hello世界{var}");
    let _ = uri_template!("hello世界{+var}");
    let _ = uri_template!("hello世界{+var:5}");
    let _ = uri_template!("hello世界{+var:5,var3*}");
    let _ = uri_template!("hello,%20word!{+var:5,var3*}");
    let _ = uri_template!("hello,%20word!%AA{+var:5,var3*}");
    let _ = uri_template!("hello,%20word!%AA{+var:5,var3*}/run{?query}#");
}
