//! The stop of a test with a message, and the report line on stderr.

/// Stops the test with `message`: writes it to stderr and unwinds with it as the payload, so
/// a test that expects a panic with this text still matches.
pub(crate) fn fail(message: &str) -> ! {
    note(message);
    std::panic::resume_unwind(Box::new(message.to_string()))
}

/// Writes one line of a replay report to stderr.
pub(crate) fn note(line: &str) {
    use std::io::Write as _;
    writeln!(std::io::stderr(), "{line}").ok();
}
