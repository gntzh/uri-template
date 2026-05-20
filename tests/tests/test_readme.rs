use uri_template::{HashValues, UriTemplate, uri_template};

#[test]
fn test_example1() -> Result<(), Box<dyn std::error::Error>> {
    let template = UriTemplate::new("https://example.com/{username}/items{?page,pageSize}")?;
    let mut values = HashValues::new();
    values.insert("username", "foo");
    values.insert("page", 1);
    values.insert("pageSize", 20);
    let uri = template.expand(&values)?;
    assert_eq!(uri, "https://example.com/foo/items?page=1&pageSize=20");
    Ok(())
}

#[test]
fn test_example2() -> Result<(), Box<dyn std::error::Error>> {
    let template = uri_template!("{+base_url}/{username}/items{?query*}");
    let mut values = HashValues::new();
    values.insert("base_url", "https://example.com");
    values.insert("username", "@foo");
    values.insert("query", [("page", 1), ("pageSize", 20)]);
    let uri = template.expand(&values)?;
    assert_eq!(uri, "https://example.com/%40foo/items?page=1&pageSize=20");
    Ok(())
}
