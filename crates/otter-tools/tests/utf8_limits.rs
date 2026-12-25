//! Non-ASCII text at the size limits: the cut may fall inside a character. The dialog previews must
//! not panic, and long text must stay text (tests/oracle.rs: "a character cut by the limit is
//! dropped").

use otter_tools::*;

/// Serves the same bytes as a file, a command's output and a web page, cut at the caller's limit.
struct Bytes {
    data: Vec<u8>,
    asked: Vec<Approval>,
}

impl Bytes {
    fn cut(&self, limit: usize) -> (Vec<u8>, bool) {
        (self.data[..self.data.len().min(limit)].to_vec(), self.data.len() > limit)
    }
}

impl Os for Bytes {
    fn list_dir(&mut self, _: &str) -> Result<Vec<DirEntry>, OsError> {
        Err(OsError::NotFound)
    }
    fn read_file(&mut self, _: &str, limit: usize) -> Result<(Vec<u8>, u64), OsError> {
        Ok((self.cut(limit).0, self.data.len() as u64))
    }
    fn file_size(&mut self, _: &str) -> Result<Option<u64>, OsError> {
        Ok(None)
    }
    fn write_file(&mut self, _: &str, _: &[u8]) -> Result<(), OsError> {
        Ok(())
    }
    fn run_command(&mut self, _: &str, _: u64, limit: usize) -> Result<CommandOutput, OsError> {
        let (output, truncated) = self.cut(limit);
        Ok(CommandOutput { status: 0, output, truncated })
    }
    fn open_app(&mut self, _: App, _: Option<&str>) -> Result<(), OsError> {
        Ok(())
    }
    fn fetch(&mut self, _: &str, limit: usize) -> Result<FetchOutput, OsError> {
        let (body, truncated) = self.cut(limit);
        Ok(FetchOutput { status: 200, content_type: "text/plain".into(), body, truncated })
    }
    fn screenshot(&mut self) -> Result<Vec<u8>, OsError> {
        Ok(Vec::new())
    }
    fn ask(&mut self, approval: &Approval) -> bool {
        self.asked.push(approval.clone());
        true
    }
}

fn session(data: Vec<u8>) -> Session<Bytes> {
    Session::new(Bytes { data, asked: Vec::new() })
}

fn call(s: &mut Session<Bytes>, tool: &str, input: &str) -> String {
    match s.call(tool, input).content.as_slice() {
        [Content::Text(t)] => t.clone(),
        other => panic!("expected one text block, got {other:?}"),
    }
}

/// Odd length before the first two-byte character, so every even byte limit splits one.
fn long_french_text() -> String {
    format!("x{}", "é".repeat(40_000))
}

#[test]
fn write_file_previews_non_ascii_text() {
    let mut s = session(Vec::new());
    let content = format!("{}é{}", "x".repeat(2047), "y".repeat(100));
    let out = call(&mut s, "write_file", &format!(r#"{{"path": "/data/note.txt", "content": "{content}"}}"#));
    assert_eq!(out, "Wrote 2149 bytes to /data/note.txt");
    assert_eq!(s.os().asked[0].detail, format!("{}\n[... 102 more bytes]", "x".repeat(2047)));
}

#[test]
fn run_command_summarises_non_ascii_text() {
    // "echo " is 5 bytes, so byte 200 falls inside the 98th two-byte character.
    let long = format!("echo {}", "é".repeat(200));
    let summary = format!("Run: echo {}…", "é".repeat(97));
    let mut s = session(b"ok".to_vec());
    assert_eq!(call(&mut s, "run_command", &format!(r#"{{"command": "{long}"}}"#)), "exit status 0\nok");
    assert_eq!(s.os().asked[0].summary, summary);
    let refused = call(&mut s, "run_command", &format!(r#"{{"command": "{long} /config"}}"#));
    assert!(refused.starts_with("refused"), "{refused}");
    assert_eq!(s.log().last().unwrap().summary, summary);
}

#[test]
fn a_character_cut_by_the_limit_is_dropped() {
    let text = long_french_text();
    let mut s = session(text.clone().into_bytes());
    let out = call(&mut s, "read_file", r#"{"path": "/data/note.txt"}"#);
    assert!(out == format!("{}\n[truncated: showing 65535 of 80001 bytes]", &text[..65_535]), "{:.80}", out);
    let out = call(&mut s, "run_command", r#"{"command": "cat /data/note.txt"}"#);
    assert!(out == format!("exit status 0\n{}\n[output truncated at 16384 bytes]", &text[..16_383]), "{:.80}", out);
    let out = call(&mut s, "fetch_url", r#"{"url": "https://example.com/"}"#);
    assert!(out == format!("HTTP 200, text/plain, 65536 bytes\n\n{}\n[truncated at 65536 bytes]", &text[..65_535]), "{:.80}", out);
}

#[test]
fn bytes_that_are_not_utf8_are_still_binary() {
    // A bad byte in the middle of long data, and a half character at the end of data that was not cut.
    let mut bad_middle = long_french_text().into_bytes();
    bad_middle[100] = 0xFF;
    for (data, size) in [(bad_middle, 80_001), (b"caf\xC3".to_vec(), 4)] {
        let mut s = session(data);
        assert_eq!(call(&mut s, "read_file", r#"{"path": "/data/a.bin"}"#), format!("[binary file, {size} bytes]"));
        assert!(call(&mut s, "run_command", r#"{"command": "cat /data/a.bin"}"#).contains("[binary output]"));
        assert!(call(&mut s, "fetch_url", r#"{"url": "https://example.com/"}"#).contains("[binary body]"));
    }
}
