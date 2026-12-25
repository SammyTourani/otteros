use otter_html::Document;

#[test]
fn test_document_text_content() {
    let mut doc = Document::new();
    let text = doc.create_text("Hello World");
    doc.append_child(0, text);

    let content = doc.text_content(0);
    assert!(content.contains("Hello"));
}

#[test]
fn test_document_title() {
    let mut doc = Document::new();
    let html = doc.create_element("html");
    let head = doc.create_element("head");
    let title = doc.create_element("title");
    let title_text = doc.create_text("My Page");

    doc.append_child(0, html);
    doc.append_child(html, head);
    doc.append_child(head, title);
    doc.append_child(title, title_text);

    let title_str = doc.title();
    assert!(title_str.contains("My Page"));
}

#[test]
fn test_document_mixed_text_elements() {
    let mut doc = Document::new();

    let html = doc.create_element("html");
    let body = doc.create_element("body");
    let p = doc.create_element("p");
    let text1 = doc.create_text("First ");
    let span = doc.create_element("span");
    let text2 = doc.create_text("nested");
    let text3 = doc.create_text(" last");

    doc.append_child(0, html);
    doc.append_child(html, body);
    doc.append_child(body, p);
    doc.append_child(p, text1);
    doc.append_child(p, span);
    doc.append_child(p, text3);
    doc.append_child(span, text2);

    let content = doc.text_content(p);
    assert!(content.contains("First"));
    assert!(content.contains("nested"));
    assert!(content.contains("last"));
}

#[test]
fn test_document_default_creation() {
    let doc = Document::default();
    // Should not panic and should have root
    assert!(doc.root().is_none()); // No html element created yet
}

#[test]
fn test_document_resolve_url() {
    let doc = Document::new();

    let result = doc.resolve_url("http://example.com/path/", "file.html");
    assert!(result.is_ok());
    let resolved = result.unwrap();
    assert!(resolved.contains("example.com"));
    assert!(resolved.contains("file.html"));
}

#[test]
fn test_document_resolve_url_absolute() {
    let doc = Document::new();

    let result = doc.resolve_url("http://example.com/", "https://other.com/page");
    assert!(result.is_ok());
    let resolved = result.unwrap();
    assert!(resolved.contains("other.com"));
}

#[test]
fn test_document_resolve_url_root_relative() {
    let doc = Document::new();

    let result = doc.resolve_url("http://example.com/path/page.html", "/other");
    assert!(result.is_ok());
    let resolved = result.unwrap();
    assert!(resolved.contains("example.com"));
    assert!(resolved.contains("/other"));
}
