#![no_main]
#[macro_use]
extern crate libfuzzer_sys;
extern crate cpp_demangle;

// Same oracle as upstream's own fuzz/fuzzers/parse_and_stringify.rs (gimli-rs/cpp_demangle):
// parse an Itanium-mangled symbol and, if parsing succeeds, demangle it to a string. A parse
// that succeeds but a demangle that panics/fails is a real bug in the library (not a harness
// artifact), so we don't catch the unwrap().
fuzz_target!(|data: &[u8]| {
    if let Ok(sym) = cpp_demangle::Symbol::new(data) {
        let _ = sym.demangle().unwrap();
    }
});
