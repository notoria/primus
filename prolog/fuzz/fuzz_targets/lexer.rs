#![no_main]
use libfuzzer_sys::fuzz_target;

extern crate prolog;

use std::str;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = str::from_utf8(data) {
        let mut stream =
            prolog::Stream::options().read(true).open_with_bytes(s);
        let mut lexer = prolog::Lexer::new(&mut stream);
        while let Ok(_) = lexer.token() {}
    }
});
