//! Settings calls of the module: a table of settings records and text buffers in linear memory.
//! The module reads no file. A text call reads the text buffer; a number goes through the argument list.
use crate::{CLEAR, RM_COSMO_WASM_BAD_CALL, STATE, address, low32, record};
use core::cell::RefCell;
use core::fmt::Write;
use ricemath_cosmo::config::ConfigError;
use ricemath_cosmo::settings::{self, Settings};

/// Status: a config text error. The kind, line, start and end are in `rm_cosmo_wasm_config_error_ptr`.
pub const STATUS_CONFIG: i32 = 104;

#[derive(Default)]
struct Store {
    table: Vec<Option<Settings>>,
    text_in: Vec<u8>,
    text_out: String,
    /// kind code, line, start, end
    cfg: [u32; 4],
}

std::thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store::default());
}

fn kind_code(e: &ConfigError) -> u32 {
    use ricemath_cosmo::config::ConfigErrorKind as K;
    match e.kind {
        K::UnknownKey => 1,
        K::UnknownSet => 2,
        K::BadNumber => 3,
        K::OutOfRange => 4,
        K::NegativeStdDev => 5,
        K::BadSyntax => 6,
        K::TooDeep => 7,
        K::DuplicateKey => 8,
        K::DuplicateSection => 9,
        _ => 10,
    }
}

fn fail_config(s: &mut Store, e: &ConfigError) -> i32 {
    s.cfg = [kind_code(e), e.line, e.start, e.end];
    set_error(STATUS_CONFIG, e.kind.text())
}

fn set_error(status: i32, reason: &str) -> i32 {
    STATE.with_borrow_mut(|st| {
        st.out.clear();
        st.error = record(status, "", reason);
    });
    status
}

fn ok() -> i32 {
    STATE.with_borrow_mut(|st| st.error = CLEAR);
    0
}

fn bad(reason: &str) -> i32 {
    set_error(RM_COSMO_WASM_BAD_CALL, reason)
}

fn with_settings<R>(
    handle: u32,
    f: impl FnOnce(&mut Store, usize) -> Result<R, i32>,
) -> Result<R, i32> {
    STORE.with_borrow_mut(|s| {
        let idx = usize::try_from(handle).ok().and_then(|h| h.checked_sub(1));
        match idx {
            Some(i) if matches!(s.table.get(i), Some(Some(_))) => f(s, i),
            _ => Err(bad("unknown settings handle")),
        }
    })
}

fn text_parts(s: &Store) -> Vec<&str> {
    core::str::from_utf8(&s.text_in)
        .unwrap_or("")
        .split('\0')
        .collect()
}

fn utf8_ok(s: &Store) -> bool {
    core::str::from_utf8(&s.text_in).is_ok()
}

fn add(s: &mut Store, v: &Settings) -> u32 {
    s.table.push(Some(*v));
    low32(s.table.len())
}

fn push_out(v: f64) {
    STATE.with_borrow_mut(|st| {
        st.out.clear();
        st.out.push(v);
    });
}

macro_rules! export {
    ($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty => $doc:literal; $body:expr) => {
        #[doc = $doc]
        // SAFETY: this uniquely named C ABI export uses only scalar arguments and results.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    };
}

export!(rm_cosmo_wasm_text(len: u32) -> u32 => "Allocates and zeros the input text buffer; returns its address.";
    STORE.with_borrow_mut(|s| { s.text_in.clear(); s.text_in.resize(usize::try_from(len).unwrap_or(0), 0); address(s.text_in.as_ptr()) }));
export!(rm_cosmo_wasm_text_out_ptr() -> u32 => "Returns the address of the last output text (not zero-terminated).";
    STORE.with_borrow(|s| address(s.text_out.as_ptr())));
export!(rm_cosmo_wasm_text_out_len() -> u32 => "Returns the byte count of the last output text.";
    STORE.with_borrow(|s| low32(s.text_out.len())));
export!(rm_cosmo_wasm_config_error_ptr() -> u32 => "Returns the address of four u32: kind code, line, start byte, end byte.";
    STORE.with_borrow(|s| address(s.cfg.as_ptr())));
export!(rm_cosmo_wasm_settings_new() -> u32 => "Returns the handle of a new record with the default settings.";
    STORE.with_borrow_mut(|s| add(s, &Settings::DEFAULT)));
export!(rm_cosmo_wasm_settings_free(handle: u32) -> i32 => "Frees a settings handle.";
    match with_settings(handle, |s, i| { if let Some(slot) = s.table.get_mut(i) { *slot = None; } Ok(()) }) { Ok(()) => ok(), Err(c) => c });
export!(rm_cosmo_wasm_settings_get(handle: u32) -> i32 => "Reads the key in the text buffer; the number is the result.";
    match with_settings(handle, |s, i| {
        let key = text_parts(s).first().copied().unwrap_or("").to_owned();
        if !utf8_ok(s) { return Err(bad("text is not UTF-8")); }
        let rec = s.table.get(i).and_then(Option::as_ref).ok_or(1)?;
        match rec.get(&key) { Ok(v) => Ok(v), Err(e) => Err(fail_config(s, &e)) }
    }) { Ok(v) => { push_out(v); ok() } Err(c) => c });
export!(rm_cosmo_wasm_settings_set(handle: u32, value: f64) -> i32 => "Sets the key in the text buffer to a number.";
    match with_settings(handle, |s, i| {
        if !utf8_ok(s) { return Err(bad("text is not UTF-8")); }
        let key = text_parts(s).first().copied().unwrap_or("").to_owned();
        let r = s.table.get_mut(i).and_then(Option::as_mut).ok_or(1)?.set(&key, value);
        r.map_err(|e| fail_config(s, &e))
    }) { Ok(()) => ok(), Err(c) => c });
export!(rm_cosmo_wasm_settings_set_named(handle: u32) -> i32 => "Sets the key to a named set or choice; the buffer holds key, a 0 byte, name.";
    match with_settings(handle, |s, i| {
        if !utf8_ok(s) { return Err(bad("text is not UTF-8")); }
        let parts: Vec<String> = text_parts(s).into_iter().map(str::to_owned).collect();
        let [key, name] = parts.as_slice() else { return Err(bad("expected key and name")) };
        let r = s.table.get_mut(i).and_then(Option::as_mut).ok_or(1)?.set_named(key, name);
        r.map_err(|e| fail_config(s, &e))
    }) { Ok(()) => ok(), Err(c) => c });

fn from_text(env: bool) -> i32 {
    STORE.with_borrow_mut(|s| {
        let Ok(text) = core::str::from_utf8(&s.text_in) else {
            return bad("text is not UTF-8");
        };
        let text = text.to_owned();
        let mut v = Settings::DEFAULT;
        let r = if env {
            v.apply_env_text(&text).map(|_| ())
        } else {
            v.apply_yaml(&text).map(|_| ())
        };
        match r {
            Ok(()) => {
                let h = add(s, &v);
                push_out(f64::from(h));
                ok()
            }
            Err(e) => fail_config(s, &e),
        }
    })
}
export!(rm_cosmo_wasm_settings_from_yaml() -> i32 => "Reads the text buffer as config text; the handle of the new record is the result.";
    from_text(false));
export!(rm_cosmo_wasm_settings_from_env_text() -> i32 => "Reads the text buffer as env text; the handle of the new record is the result.";
    from_text(true));
export!(rm_cosmo_wasm_settings_yaml(handle: u32) -> i32 => "Writes the config text of the record to the output text.";
    match with_settings(handle, |s, i| { let t = s.table.get(i).and_then(Option::as_ref).ok_or(1)?.yaml().to_string(); s.text_out = t; Ok(()) }) { Ok(()) => ok(), Err(c) => c });
export!(rm_cosmo_wasm_settings_fingerprint(handle: u32) -> i32 => "Writes the fingerprint as 16 hex digits to the output text.";
    match with_settings(handle, |s, i| {
        let f = s.table.get(i).and_then(Option::as_ref).ok_or(1)?.fingerprint();
        s.text_out.clear();
        let _ = write!(s.text_out, "{f:016x}");
        Ok(())
    }) { Ok(()) => ok(), Err(c) => c });

// Function numbers of the table that have a `_with` form: age, angular_diameter_distance,
// comoving_distance, distance_modulus, lookback_time, luminosity_distance.
export!(rm_cosmo_wasm_call_with(handle: u32, function: u32) -> i32 => "Runs a function with the model of the settings; the argument list holds one redshift.";
    match with_settings(handle, |s, i| {
        let z = STATE.with_borrow(|st| match st.args.as_slice() { [z] => Some(*z), _ => None });
        let Some(z) = z else { return Err(bad("wrong argument count")) };
        let rec = s.table.get(i).and_then(Option::as_ref).ok_or(1)?;
        let r = match function {
            1 => settings::age_with(rec, z),
            2 => settings::angular_diameter_distance_with(rec, z),
            4 => settings::comoving_distance_with(rec, z),
            12 => settings::distance_modulus_with(rec, z),
            18 => settings::lookback_time_with(rec, z),
            19 => settings::luminosity_distance_with(rec, z),
            _ => return Err(bad("function has no settings form")),
        };
        r.map_err(|e| { let st = crate::error_record(&e); STATE.with_borrow_mut(|x| { x.out.clear(); x.error = st; }); st.status })
    }) { Ok(v) => { push_out(v); ok() } Err(c) => c });
