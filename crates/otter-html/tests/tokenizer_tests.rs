use otter_html::{Tokenizer, Token};

#[test]
fn test_tokenizer_simple() {
    let mut tokenizer = Tokenizer::new("<div>Hello</div>");
    let tokens = tokenizer.tokenize();
    assert!(!tokens.is_empty());
    assert!(tokens.iter().any(|t| matches!(t, Token::StartTag { name, .. } if name == "div")));
    assert!(tokens.iter().any(|t| matches!(t, Token::EndTag { name } if name == "div")));
}

#[test]
fn test_tokenizer_doctype() {
    let mut tokenizer = Tokenizer::new("<!DOCTYPE html><html></html>");
    let tokens = tokenizer.tokenize();
    assert!(!tokens.is_empty());
    assert!(matches!(tokens[0], Token::Doctype { .. }));
}

#[test]
fn test_tokenizer_attributes() {
    let mut tokenizer = Tokenizer::new(r#"<div class="test" id="myid"></div>"#);
    let tokens = tokenizer.tokenize();
    assert!(!tokens.is_empty());

    // Check if StartTag token exists with attributes
    let found = tokens.iter().any(|t| {
        matches!(t, Token::StartTag { name, attrs, .. } if {
            name == "div" && attrs.contains_key("class") && attrs.contains_key("id")
        })
    });
    assert!(found, "StartTag with attributes not found");
}

#[test]
fn test_tokenizer_comments() {
    let mut tokenizer = Tokenizer::new("<!-- This is a comment -->");
    let tokens = tokenizer.tokenize();
    assert!(!tokens.is_empty());
    let has_comment = tokens.iter().any(|t| matches!(t, Token::Comment(_)));
    assert!(has_comment, "Comment token not found");
}

#[test]
fn test_tokenizer_nested_tags() {
    let mut tokenizer = Tokenizer::new("<div><p><span>text</span></p></div>");
    let tokens = tokenizer.tokenize();
    assert!(tokens.len() > 5);
}

#[test]
fn test_tokenizer_text_nodes() {
    let mut tokenizer = Tokenizer::new("Hello World");
    let tokens = tokenizer.tokenize();
    let has_text = tokens.iter().any(|t| matches!(t, Token::Character('H')));
    assert!(has_text, "Text content not tokenized");
}

#[test]
fn test_tokenizer_mixed_content() {
    let mut tokenizer = Tokenizer::new("<div>Text <span>nested</span> more text</div>");
    let tokens = tokenizer.tokenize();
    assert!(!tokens.is_empty());
    assert!(tokens.iter().any(|t| matches!(t, Token::StartTag { name, .. } if name == "div")));
    assert!(tokens.iter().any(|t| matches!(t, Token::StartTag { name, .. } if name == "span")));
}
