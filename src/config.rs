//! The error type and the text scanners of the config text of [`Settings`](crate::settings::Settings).
//!
//! The core reads no file and no environment. It scans text that the caller gives it, without
//! memory allocation. The grammar is a small subset of YAML 1.2 (the section `cosmo` of a `.yml`
//! file) and the `.env` form `RICEMATH_COSMO_<KEY>=value`. The scanners are written from the
//! grammar in `docs/pages/settings.md`; no YAML library was read.
//!
//! ```
//! use ricemath_cosmo::settings::Settings;
//! let mut s = Settings::DEFAULT;
//! let n = s.apply_yaml("cosmo:\n  halo_overdensity: 500\n").unwrap();
//! assert_eq!(n, 1);
//! assert_eq!(s.halo_overdensity, 500.0);
//! ```

use core::fmt;

/// The kind of a config text error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigErrorKind {
    /// A key that the library does not have.
    UnknownKey,
    /// A set name that is not a named set of the field.
    UnknownSet,
    /// A value that is not a finite number.
    BadNumber,
    /// A number outside the range of its key.
    OutOfRange,
    /// A standard deviation below 0.
    NegativeStdDev,
    /// Text that is not in the accepted subset.
    BadSyntax,
    /// A block deeper than two levels below the section name.
    TooDeep,
    /// A key that occurs two times.
    DuplicateKey,
    /// The section `cosmo` occurs two times.
    DuplicateSection,
    /// Correct YAML outside the subset (a list, an anchor, a flow mapping).
    NotSupported,
}

impl ConfigErrorKind {
    /// The text of the kind.
    ///
    /// # Usage
    ///
    /// Call it with checked inputs; it allocates nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_cosmo::config::ConfigErrorKind;
    /// assert_eq!(ConfigErrorKind::UnknownKey.text(), "unknown key");
    /// ```
    ///
    /// # See also
    ///
    /// - Display of [`ConfigError`].
    ///
    /// # References
    ///
    /// - Method: `docs/methods/config.md#configerrorkindtext`
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::UnknownKey => "unknown key",
            Self::UnknownSet => "unknown set name",
            Self::BadNumber => "not a finite number",
            Self::OutOfRange => "value outside its range",
            Self::NegativeStdDev => "negative standard deviation",
            Self::BadSyntax => "text outside the accepted syntax",
            Self::TooDeep => "block deeper than two levels",
            Self::DuplicateKey => "key occurs two times",
            Self::DuplicateSection => "section occurs two times",
            Self::NotSupported => "YAML outside the accepted subset",
        }
    }
}

/// An error of the config text: the kind, the line (first line 1; 0 for a call of `set`) and the
/// byte range of the key or value that is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigError {
    /// What is wrong.
    pub kind: ConfigErrorKind,
    /// The line number, first line 1; 0 for a call of `set`.
    pub line: u32,
    /// The first byte of the key or value in the text.
    pub start: u32,
    /// The byte after the last byte of the key or value in the text.
    pub end: u32,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind.text())
    }
}

impl core::error::Error for ConfigError {}

pub(crate) const ENV_PREFIX: &str = "RICEMATH_COSMO_";

/// One `key: value` line (or a block header) of a text.
#[derive(Clone, Copy)]
pub(crate) struct Entry {
    pub line: u32,
    pub ks: usize,
    pub ke: usize,
    pub vs: usize,
    pub ve: usize,
    /// The key range of the block header, or `ps == pe` for none.
    pub ps: usize,
    pub pe: usize,
    pub header: bool,
    pub env: bool,
}

pub(crate) type Sink<'a> = &'a mut dyn FnMut(&Entry) -> Result<(), ConfigError>;

pub(crate) fn err(kind: ConfigErrorKind, line: u32, start: usize, end: usize) -> ConfigError {
    ConfigError {
        kind,
        line,
        start: u32::try_from(start).unwrap_or(u32::MAX),
        end: u32::try_from(end).unwrap_or(u32::MAX),
    }
}

/// The full key of an entry in `buf`: `parent.key`, `set` giving the parent, `.env` names in
/// lower case with `__` as `.`.
pub(crate) fn env_key<'a>(name: &[u8], buf: &'a mut [u8; 96]) -> Option<&'a str> {
    let mut n = 0usize;
    let mut i = 0usize;
    while i < name.len() {
        let c = at(name, i);
        if !(c.is_ascii_alphanumeric() || c == b'_') || n >= buf.len() {
            return None;
        }
        if c == b'_' && i + 1 < name.len() && at(name, i + 1) == b'_' {
            put_byte(buf, n, b'.');
            i += 2;
        } else {
            put_byte(buf, n, c.to_ascii_lowercase());
            i += 1;
        }
        n += 1;
    }
    core::str::from_utf8(buf.get(..n)?).ok()
}

pub(crate) fn full_key<'a>(
    text: &str,
    e: &Entry,
    buf: &'a mut [u8; 96],
) -> Result<&'a str, ConfigError> {
    let bad = || err(ConfigErrorKind::UnknownKey, e.line, e.ks, e.ke);
    let b = text.as_bytes();
    if e.env {
        return env_key(sub(b, e.ks, e.ke), buf).ok_or_else(bad);
    }
    let mut n = 0usize;
    let mut put = |c: u8, n: &mut usize| -> Result<(), ConfigError> {
        if *n >= buf.len() {
            return Err(bad());
        }
        put_byte(buf, *n, c);
        *n += 1;
        Ok(())
    };
    if e.pe > e.ps {
        for &c in sub(b, e.ps, e.pe) {
            put(c, &mut n)?;
        }
        if &sub(b, e.ks, e.ke) != b"set" {
            put(b'.', &mut n)?;
            for &c in sub(b, e.ks, e.ke) {
                put(c, &mut n)?;
            }
        }
    } else {
        for &c in sub(b, e.ks, e.ke) {
            put(c, &mut n)?;
        }
    }
    core::str::from_utf8(buf.get(..n).unwrap_or(&[])).map_err(|_| bad())
}

fn put_byte(buf: &mut [u8; 96], n: usize, c: u8) {
    if let Some(slot) = buf.get_mut(n) {
        *slot = c;
    }
}

fn at(b: &[u8], i: usize) -> u8 {
    b.get(i).copied().unwrap_or(0)
}

fn sub(b: &[u8], s: usize, e: usize) -> &[u8] {
    b.get(s..e).unwrap_or(&[])
}

fn is_ws(c: u8) -> bool {
    c == b' ' || c == b'\t'
}

/// The end of the content of `[s, e)` without the comment and trailing white space.
fn content_end(b: &[u8], s: usize, e: usize) -> usize {
    let mut q = 0u8;
    let mut i = s;
    let mut cut = e;
    while i < e {
        let c = at(b, i);
        if q != 0 {
            if c == q {
                q = 0;
            }
        } else if c == b'\'' || c == b'"' {
            q = c;
        } else if c == b'#' && (i == s || is_ws(at(b, i - 1))) {
            cut = i;
            break;
        }
        i += 1;
    }
    while cut > s && is_ws(at(b, cut - 1)) {
        cut -= 1;
    }
    cut
}

/// Splits `[cs, ce)` into `key: value`. Returns the key range and the value range (inside the
/// quotes when quoted); an empty value range means a block header.
fn parse_kv(
    b: &[u8],
    line: u32,
    cs: usize,
    ce: usize,
) -> Result<(usize, usize, usize, usize), ConfigError> {
    let whole = |k| err(k, line, cs, ce);
    let c0 = at(b, cs);
    if c0 == b'[' || c0 == b'{' || c0 == b'&' || c0 == b'*' || c0 == b'!' || c0 == b'?' {
        return Err(whole(ConfigErrorKind::NotSupported));
    }
    if c0 == b'-' && (cs + 1 == ce || is_ws(at(b, cs + 1))) {
        return Err(whole(ConfigErrorKind::NotSupported));
    }
    let mut colon = None;
    for (i, &c) in sub(b, cs, ce).iter().enumerate() {
        if c == b':' && (cs + i + 1 == ce || is_ws(at(b, cs + i + 1))) {
            colon = Some(cs + i);
            break;
        }
    }
    let Some(colon) = colon else {
        return Err(whole(ConfigErrorKind::BadSyntax));
    };
    let mut ke = colon;
    while ke > cs && is_ws(at(b, ke - 1)) {
        ke -= 1;
    }
    if ke == cs
        || !sub(b, cs, ke)
            .iter()
            .all(|&c| c.is_ascii_alphanumeric() || c == b'_' || c == b'.' || c == b'-')
    {
        return Err(err(
            ConfigErrorKind::BadSyntax,
            line,
            cs,
            ke.max(cs + 1).min(ce),
        ));
    }
    let mut vs = colon + 1;
    while vs < ce && is_ws(at(b, vs)) {
        vs += 1;
    }
    let ve = ce;
    if vs == ve {
        return Ok((cs, ke, vs, ve));
    }
    let v0 = at(b, vs);
    if matches!(
        v0,
        b'[' | b'{' | b'&' | b'*' | b'!' | b'|' | b'>' | b'%' | b'@' | b'`'
    ) || (v0 == b'-' && vs + 1 < ve && is_ws(at(b, vs + 1)))
    {
        return Err(err(ConfigErrorKind::NotSupported, line, vs, ve));
    }
    if v0 == b'"' || v0 == b'\'' {
        if ve - vs < 2 || at(b, ve - 1) != v0 || sub(b, vs + 1, ve - 1).contains(&v0) {
            return Err(err(ConfigErrorKind::BadSyntax, line, vs, ve));
        }
        return Ok((cs, ke, vs + 1, ve - 1));
    }
    // A text with a `/` is a fraction `p/q` or a bad number: its checker gives the error.
    let slash = sub(b, vs, ve).contains(&b'/');
    if !sub(b, vs, ve).iter().all(|&c| {
        c.is_ascii_alphanumeric()
            || matches!(c, b'_' | b'.' | b'+' | b'-')
            || (slash && matches!(c, b'/' | b' '))
    }) {
        return Err(err(ConfigErrorKind::BadSyntax, line, vs, ve));
    }
    Ok((cs, ke, vs, ve))
}

#[derive(Clone, Copy)]
struct Pending {
    level2: bool,
    line: u32,
    ks: usize,
    ke: usize,
}

#[derive(Default)]
struct YamlState {
    base: Option<usize>,
    blk: Option<usize>,
    parent: (usize, usize),
    pend: Option<Pending>,
    in_cosmo: bool,
    seen_cosmo: bool,
}

fn pend_err(p: Pending) -> ConfigError {
    err(ConfigErrorKind::BadSyntax, p.line, p.ks, p.ke)
}

impl YamlState {
    /// A line with no indent: opens or closes the `cosmo` section.
    fn top_line(
        &mut self,
        b: &[u8],
        line_no: u32,
        cs: usize,
        ce: usize,
    ) -> Result<(), ConfigError> {
        if let Some(p) = self.pend.take() {
            return Err(pend_err(p));
        }
        self.blk = None;
        self.parent = (0, 0);
        self.base = None;
        let named = sub(b, cs, ce).starts_with(b"cosmo")
            && sub(b, cs + 5, ce).iter().find(|&&c| !is_ws(c)) == Some(&b':');
        self.in_cosmo = false;
        if named {
            let (ks, ke, vs, ve) = parse_kv(b, line_no, cs, ce)?;
            if self.seen_cosmo {
                return Err(err(ConfigErrorKind::DuplicateSection, line_no, ks, ke));
            }
            if vs != ve {
                return Err(err(ConfigErrorKind::BadSyntax, line_no, vs, ve));
            }
            self.seen_cosmo = true;
            self.in_cosmo = true;
        }
        Ok(())
    }

    /// A key of the first level inside the `cosmo` section.
    fn base_line(
        &mut self,
        b: &[u8],
        entry: &mut Entry,
        cs: usize,
        ce: usize,
        f: Sink<'_>,
    ) -> Result<(), ConfigError> {
        let line_no = entry.line;
        if let Some(p) = self.pend.take() {
            return Err(pend_err(p));
        }
        self.blk = None;
        let (ks, ke, vs, ve) = parse_kv(b, line_no, cs, ce)?;
        entry.ks = ks;
        entry.ke = ke;
        entry.vs = vs;
        entry.ve = ve;
        if vs == ve {
            self.parent = (ks, ke);
            entry.header = true;
            self.pend = Some(Pending {
                level2: false,
                line: line_no,
                ks,
                ke,
            });
        } else {
            self.parent = (0, 0);
        }
        f(entry)
    }

    /// A key of the second level. Returns after the entry was passed on.
    fn nested_line(
        &mut self,
        b: &[u8],
        entry: &mut Entry,
        indent: usize,
        cs: usize,
        ce: usize,
        f: Sink<'_>,
    ) -> Result<(), ConfigError> {
        let line_no = entry.line;
        if self.blk.is_none() {
            if self.pend.is_some_and(|p| !p.level2) {
                self.blk = Some(indent);
            } else {
                return Err(err(ConfigErrorKind::BadSyntax, line_no, cs, ce));
            }
        }
        let bi = self.blk.unwrap_or(indent);
        if indent > bi {
            let kend = parse_kv(b, line_no, cs, ce).map_or(ce, |t| t.1);
            return Err(err(ConfigErrorKind::TooDeep, line_no, cs, kend));
        }
        if indent < bi {
            return Err(err(ConfigErrorKind::BadSyntax, line_no, cs, ce));
        }
        if let Some(p) = self.pend.take() {
            if p.level2 {
                return Err(pend_err(p));
            }
        }
        let (ks, ke, vs, ve) = parse_kv(b, line_no, cs, ce)?;
        if vs == ve {
            self.pend = Some(Pending {
                level2: true,
                line: line_no,
                ks,
                ke,
            });
            return Ok(());
        }
        entry.ks = ks;
        entry.ke = ke;
        entry.vs = vs;
        entry.ve = ve;
        entry.ps = self.parent.0;
        entry.pe = self.parent.1;
        f(entry)
    }

    /// A content line inside the `cosmo` section.
    fn section_line(
        &mut self,
        b: &[u8],
        line_no: u32,
        pos: usize,
        cs: usize,
        ce: usize,
        f: Sink<'_>,
    ) -> Result<(), ConfigError> {
        if let Some(i) = sub(b, pos, cs).iter().position(|&c| c == b'\t') {
            let t = pos + i;
            return Err(err(ConfigErrorKind::BadSyntax, line_no, t, t + 1));
        }
        let indent = cs - pos;
        let base_i = *self.base.get_or_insert(indent);
        if indent < base_i {
            return Err(err(ConfigErrorKind::BadSyntax, line_no, cs, ce));
        }
        let mut entry = Entry {
            line: line_no,
            ks: 0,
            ke: 0,
            vs: 0,
            ve: 0,
            ps: 0,
            pe: 0,
            header: false,
            env: false,
        };
        if indent == base_i {
            self.base_line(b, &mut entry, cs, ce, f)
        } else {
            self.nested_line(b, &mut entry, indent, cs, ce, f)
        }
    }
}

/// Scans the `.yml` text. Stops before the line `stop_line` when it is not 0.
pub(crate) fn scan_yaml(text: &str, stop_line: u32, f: Sink<'_>) -> Result<(), ConfigError> {
    let b = text.as_bytes();
    let (mut pos, mut line_no) = (0usize, 0u32);
    let (mut seen_content, mut seen_doc) = (false, false);
    let mut st = YamlState::default();
    while pos < b.len() {
        let mut end = pos;
        while end < b.len() && at(b, end) != b'\n' {
            end += 1;
        }
        let next = end + 1;
        let mut lend = end;
        if lend > pos && at(b, lend - 1) == b'\r' {
            lend -= 1;
        }
        line_no += 1;
        if stop_line != 0 && line_no >= stop_line {
            return Ok(());
        }
        let mut cs = pos;
        while cs < lend && is_ws(at(b, cs)) {
            cs += 1;
        }
        let ce = content_end(b, cs, lend);
        if ce > cs {
            let top = cs == pos;
            if top && &sub(b, cs, ce) == b"---" {
                if seen_content || seen_doc {
                    return Err(err(ConfigErrorKind::BadSyntax, line_no, cs, ce));
                }
                seen_doc = true;
            } else {
                seen_content = true;
                if top {
                    st.top_line(b, line_no, cs, ce)?;
                } else if st.in_cosmo {
                    st.section_line(b, line_no, pos, cs, ce, f)?;
                }
            }
        }
        pos = next;
    }
    match st.pend {
        Some(p) if stop_line == 0 => Err(pend_err(p)),
        _ => Ok(()),
    }
}

/// Scans the text of a `.env` file.
pub(crate) fn scan_env(text: &str, stop_line: u32, f: Sink<'_>) -> Result<(), ConfigError> {
    let b = text.as_bytes();
    let (mut pos, mut line_no) = (0usize, 0u32);
    while pos < b.len() {
        let mut end = pos;
        while end < b.len() && at(b, end) != b'\n' {
            end += 1;
        }
        let next = end + 1;
        let mut lend = end;
        if lend > pos && at(b, lend - 1) == b'\r' {
            lend -= 1;
        }
        line_no += 1;
        if stop_line != 0 && line_no >= stop_line {
            return Ok(());
        }
        let mut s = pos;
        while s < lend && is_ws(at(b, s)) {
            s += 1;
        }
        while lend > s && is_ws(at(b, lend - 1)) {
            lend -= 1;
        }
        if s < lend && at(b, s) != b'#' {
            if sub(b, s, lend).starts_with(b"export ") {
                s += 7;
                while s < lend && is_ws(at(b, s)) {
                    s += 1;
                }
            }
            if sub(b, s, lend).starts_with(ENV_PREFIX.as_bytes()) {
                let ks = s + ENV_PREFIX.len();
                let Some(eq) = sub(b, s, lend)
                    .iter()
                    .position(|&c| c == b'=')
                    .map(|i| s + i)
                else {
                    return Err(err(ConfigErrorKind::BadSyntax, line_no, s, lend));
                };
                let mut ke = eq;
                while ke > ks && is_ws(at(b, ke - 1)) {
                    ke -= 1;
                }
                let (mut vs, mut ve) = (eq + 1, lend);
                while vs < ve && is_ws(at(b, vs)) {
                    vs += 1;
                }
                if ve - vs >= 1 && (at(b, vs) == b'"' || at(b, vs) == b'\'') {
                    let q = at(b, vs);
                    if ve - vs < 2 || at(b, ve - 1) != q {
                        return Err(err(ConfigErrorKind::BadSyntax, line_no, vs, ve));
                    }
                    vs += 1;
                    ve -= 1;
                }
                f(&Entry {
                    line: line_no,
                    ks,
                    ke,
                    vs,
                    ve,
                    ps: 0,
                    pe: 0,
                    header: false,
                    env: true,
                })?;
            }
        }
        pos = next;
    }
    Ok(())
}

pub(crate) fn scan(text: &str, env: bool, stop: u32, f: Sink<'_>) -> Result<(), ConfigError> {
    if env {
        scan_env(text, stop, f)
    } else {
        scan_yaml(text, stop, f)
    }
}
