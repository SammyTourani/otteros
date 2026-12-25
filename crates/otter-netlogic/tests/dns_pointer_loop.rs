//! A reply built to keep name parsing going forever must be ignored like any other malformed reply.
//! It runs on its own thread, so a parser that never returns fails the test instead of hanging it.

use otter_netlogic::dns::{Lookup, Step};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn a_loop_behind_many_pointers_is_ignored() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let (mut lookup, query) = Lookup::start("otter.test", 0, 5_000, Box::new(|| 7)).expect("valid name");
        // A 50-byte reply: header, then a question name of 18 compression pointers, each aimed at
        // the next one, and a 19th aimed back at the 18th.
        let mut reply = query[..2].to_vec();
        reply.extend_from_slice(&[0x81, 0x80, 0, 1, 0, 0, 0, 0, 0, 0]);
        for i in 0..18u16 {
            reply.extend_from_slice(&(0xC000 | (14 + 2 * i)).to_be_bytes());
        }
        reply.extend_from_slice(&(0xC000 | 46u16).to_be_bytes());
        assert_eq!(reply.len(), 50);
        let _ = tx.send(lookup.on_response(&reply, 10));
    });
    let step = rx.recv_timeout(Duration::from_secs(10)).expect("parsing the reply must end");
    assert!(matches!(step, Step::Wait { .. }), "a malformed reply is ignored, got {step:?}");
}
