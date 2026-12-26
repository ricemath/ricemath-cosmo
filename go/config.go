package cosmo

import (
	"bytes"
	"math"
	"strconv"
)

// ConfigErrorKind is the kind of a config text error.
type ConfigErrorKind int

// The kinds of config text error, in the order of the Rust enum.
const (
	// ConfigUnknownKey is a key that the library does not have.
	ConfigUnknownKey ConfigErrorKind = iota
	// ConfigUnknownSet is a set name that is not a named set of the field.
	ConfigUnknownSet
	// ConfigBadNumber is a value that is not a finite number.
	ConfigBadNumber
	// ConfigOutOfRange is a number outside the range of its key.
	ConfigOutOfRange
	// ConfigNegativeStdDev is a standard deviation below 0.
	ConfigNegativeStdDev
	// ConfigBadSyntax is text that is not in the accepted subset.
	ConfigBadSyntax
	// ConfigTooDeep is a block deeper than two levels below the section name.
	ConfigTooDeep
	// ConfigDuplicateKey is a key that occurs two times.
	ConfigDuplicateKey
	// ConfigDuplicateSection is a section cosmo that occurs two times.
	ConfigDuplicateSection
	// ConfigNotSupported is correct YAML outside the subset (a list, an anchor, a flow mapping).
	ConfigNotSupported
)

// Text returns the text of the kind, the same as the Rust text.
func (k ConfigErrorKind) Text() string {
	switch k {
	case ConfigUnknownKey:
		return "unknown key"
	case ConfigUnknownSet:
		return "unknown set name"
	case ConfigBadNumber:
		return "not a finite number"
	case ConfigOutOfRange:
		return "value outside its range"
	case ConfigNegativeStdDev:
		return "negative standard deviation"
	case ConfigBadSyntax:
		return "text outside the accepted syntax"
	case ConfigTooDeep:
		return "block deeper than two levels"
	case ConfigDuplicateKey:
		return "key occurs two times"
	case ConfigDuplicateSection:
		return "section occurs two times"
	case ConfigNotSupported:
		return "YAML outside the accepted subset"
	default:
		return "YAML outside the accepted subset"
	}
}

// ConfigError is an error of the config text: the kind, the line (first line 1; 0 for a call
// of Set) and the byte range [Start, End) of the key or value that is wrong.
type ConfigError struct {
	Kind       ConfigErrorKind
	Line       uint32
	Start, End uint32
}

// Error returns "line N: text", the same as the Rust Display.
func (e *ConfigError) Error() string {
	return "line " + strconv.FormatUint(uint64(e.Line), 10) + ": " + e.Kind.Text()
}

const envPrefix = "RICEMATH_COSMO_"

func cerr(kind ConfigErrorKind, line uint32, start, end int) *ConfigError {
	return &ConfigError{Kind: kind, Line: line, Start: clampU32(start), End: clampU32(end)}
}

// entry is one `key: value` line (or a block header) of a text.
type entry struct {
	line           uint32
	ks, ke, vs, ve int
	ps, pe         int
	header, env    bool
}

type sink func(*entry) *ConfigError

func at(b []byte, i int) byte {
	if i < 0 || i >= len(b) {
		return 0
	}
	return b[i]
}

func sub(b []byte, s, e int) []byte {
	if s < 0 || e > len(b) || s > e {
		return nil
	}
	return b[s:e]
}

func isWS(c byte) bool { return c == ' ' || c == '\t' }

func isAlnum(c byte) bool {
	return c >= '0' && c <= '9' || c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z'
}

const keyBuf = 96

// envKey maps the name of a .env line to a key: lower case, "__" as ".".
func envKey(name []byte) (string, bool) {
	buf := make([]byte, 0, keyBuf)
	for i := 0; i < len(name); {
		c := name[i]
		if (!isAlnum(c) && c != '_') || len(buf) >= keyBuf {
			return "", false
		}
		if c == '_' && i+1 < len(name) && name[i+1] == '_' {
			buf = append(buf, '.')
			i += 2
		} else {
			if c >= 'A' && c <= 'Z' {
				c += 'a' - 'A'
			}
			buf = append(buf, c)
			i++
		}
	}
	return string(buf), true
}

func fullKey(text string, e *entry) (string, *ConfigError) {
	bad := func() *ConfigError { return cerr(ConfigUnknownKey, e.line, e.ks, e.ke) }
	b := []byte(text)
	if e.env {
		k, ok := envKey(sub(b, e.ks, e.ke))
		if !ok {
			return "", bad()
		}
		return k, nil
	}
	buf := make([]byte, 0, keyBuf)
	put := func(s []byte) bool {
		for _, c := range s {
			if len(buf) >= keyBuf {
				return false
			}
			buf = append(buf, c)
		}
		return true
	}
	if e.pe > e.ps {
		if !put(sub(b, e.ps, e.pe)) {
			return "", bad()
		}
		if string(sub(b, e.ks, e.ke)) != "set" {
			if !put([]byte{'.'}) || !put(sub(b, e.ks, e.ke)) {
				return "", bad()
			}
		}
	} else if !put(sub(b, e.ks, e.ke)) {
		return "", bad()
	}
	return string(buf), nil
}

// contentEnd is the end of the content of [s, e) without the comment and trailing white space.
func contentEnd(b []byte, s, e int) int {
	var q byte
	cut := e
	for i := s; i < e; i++ {
		c := at(b, i)
		switch {
		case q != 0:
			if c == q {
				q = 0
			}
		case c == '\'' || c == '"':
			q = c
		case c == '#' && (i == s || isWS(at(b, i-1))):
			cut = i
		}
		if cut != e {
			break
		}
	}
	for cut > s && isWS(at(b, cut-1)) {
		cut--
	}
	return cut
}

func containsByte(s []byte, c byte) bool {
	for _, x := range s {
		if x == c {
			return true
		}
	}
	return false
}

// kvColon returns the index of the first `:` that ends a key in [cs, ce), or -1.
func kvColon(b []byte, cs, ce int) int {
	for i, c := range sub(b, cs, ce) {
		if c == ':' && (cs+i+1 == ce || isWS(at(b, cs+i+1))) {
			return cs + i
		}
	}
	return -1
}

// kvKeyOK tells whether [cs, ke) is a plain key.
func kvKeyOK(b []byte, cs, ke int) bool {
	if ke == cs {
		return false
	}
	for _, c := range sub(b, cs, ke) {
		if !isAlnum(c) && c != '_' && c != '.' && c != '-' {
			return false
		}
	}
	return true
}

// kvStartBad tells whether the line starts with a character that the reader does not support.
func kvStartBad(b []byte, cs, ce int) bool {
	c0 := at(b, cs)
	if c0 == '[' || c0 == '{' || c0 == '&' || c0 == '*' || c0 == '!' || c0 == '?' {
		return true
	}
	return c0 == '-' && (cs+1 == ce || isWS(at(b, cs+1)))
}

// kvValue checks the value range [vs, ve) and gives the range inside the quotes when quoted.
func kvValue(b []byte, line uint32, vs, ve int) (start, end int, err *ConfigError) {
	v0 := at(b, vs)
	switch v0 {
	case '[', '{', '&', '*', '!', '|', '>', '%', '@', '`':
		return 0, 0, cerr(ConfigNotSupported, line, vs, ve)
	}
	if v0 == '-' && vs+1 < ve && isWS(at(b, vs+1)) {
		return 0, 0, cerr(ConfigNotSupported, line, vs, ve)
	}
	if v0 == '"' || v0 == '\'' {
		if ve-vs < 2 || at(b, ve-1) != v0 || containsByte(sub(b, vs+1, ve-1), v0) {
			return 0, 0, cerr(ConfigBadSyntax, line, vs, ve)
		}
		return vs + 1, ve - 1, nil
	}
	slash := containsByte(sub(b, vs, ve), '/')
	for _, c := range sub(b, vs, ve) {
		if !isAlnum(c) && c != '_' && c != '.' && c != '+' && c != '-' && (!slash || (c != '/' && c != ' ')) {
			return 0, 0, cerr(ConfigBadSyntax, line, vs, ve)
		}
	}
	return vs, ve, nil
}

// parseKV splits [cs, ce) into `key: value`. It gives the key range and the value range
// (inside the quotes when quoted); an empty value range means a block header.
func parseKV(b []byte, line uint32, cs, ce int) (ks, ke, vs, ve int, e *ConfigError) {
	if kvStartBad(b, cs, ce) {
		return 0, 0, 0, 0, cerr(ConfigNotSupported, line, cs, ce)
	}
	colon := kvColon(b, cs, ce)
	if colon < 0 {
		return 0, 0, 0, 0, cerr(ConfigBadSyntax, line, cs, ce)
	}
	ke = colon
	for ke > cs && isWS(at(b, ke-1)) {
		ke--
	}
	if !kvKeyOK(b, cs, ke) {
		end := min(max(ke, cs+1), ce)
		return 0, 0, 0, 0, cerr(ConfigBadSyntax, line, cs, end)
	}
	vs = colon + 1
	for vs < ce && isWS(at(b, vs)) {
		vs++
	}
	if vs == ce {
		return cs, ke, vs, ce, nil
	}
	vs, ve, e = kvValue(b, line, vs, ce)
	if e != nil {
		return 0, 0, 0, 0, e
	}
	return cs, ke, vs, ve, nil
}

type pending struct {
	level2 bool
	line   uint32
	ks, ke int
}

// yamlScan holds the state of scanYAML.
type yamlScan struct {
	b                                      []byte
	f                                      sink
	lineNo                                 uint32
	seenContent, seenDoc, inCosmo, seenCos bool
	base, blk                              int
	parent                                 [2]int
	pend                                   *pending
}

func (y *yamlScan) pendErr(p *pending) *ConfigError {
	return cerr(ConfigBadSyntax, p.line, p.ks, p.ke)
}

// isCosmoHeader tells whether the content c starts the section `cosmo:`.
func isCosmoHeader(b []byte, cs, ce int) bool {
	c := sub(b, cs, ce)
	if len(c) < 5 || string(c[:5]) != "cosmo" {
		return false
	}
	for _, x := range sub(b, cs+5, ce) {
		if !isWS(x) {
			return x == ':'
		}
	}
	return false
}

// topLine handles a line that starts in column 0 (not a document marker).
func (y *yamlScan) topLine(cs, ce int) *ConfigError {
	if y.pend != nil {
		return y.pendErr(y.pend)
	}
	y.blk = -1
	y.parent = [2]int{}
	y.base = -1
	y.inCosmo = false
	if !isCosmoHeader(y.b, cs, ce) {
		return nil
	}
	ks, ke, vs, ve, e := parseKV(y.b, y.lineNo, cs, ce)
	if e != nil {
		return e
	}
	if y.seenCos {
		return cerr(ConfigDuplicateSection, y.lineNo, ks, ke)
	}
	if vs != ve {
		return cerr(ConfigBadSyntax, y.lineNo, vs, ve)
	}
	y.seenCos = true
	y.inCosmo = true
	return nil
}

// baseLine handles a line at the base indent of the section.
func (y *yamlScan) baseLine(cs, ce int) *ConfigError {
	if y.pend != nil {
		return y.pendErr(y.pend)
	}
	y.blk = -1
	ks, ke, vs, ve, e := parseKV(y.b, y.lineNo, cs, ce)
	if e != nil {
		return e
	}
	ent := entry{line: y.lineNo, ks: ks, ke: ke, vs: vs, ve: ve}
	if vs == ve {
		y.parent = [2]int{ks, ke}
		ent.header = true
		y.pend = &pending{level2: false, line: y.lineNo, ks: ks, ke: ke}
	} else {
		y.parent = [2]int{}
	}
	return y.f(&ent)
}

// blockLine handles a line that is indented more than the base of the section.
func (y *yamlScan) blockLine(indent, cs, ce int) *ConfigError {
	if y.blk < 0 {
		if y.pend == nil || y.pend.level2 {
			return cerr(ConfigBadSyntax, y.lineNo, cs, ce)
		}
		y.blk = indent
	}
	if indent > y.blk {
		kend := ce
		if _, k2, _, _, e := parseKV(y.b, y.lineNo, cs, ce); e == nil {
			kend = k2
		}
		return cerr(ConfigTooDeep, y.lineNo, cs, kend)
	}
	if indent < y.blk {
		return cerr(ConfigBadSyntax, y.lineNo, cs, ce)
	}
	if p := y.pend; p != nil {
		y.pend = nil
		if p.level2 {
			return y.pendErr(p)
		}
	}
	ks, ke, vs, ve, e := parseKV(y.b, y.lineNo, cs, ce)
	if e != nil {
		return e
	}
	if vs == ve {
		y.pend = &pending{level2: true, line: y.lineNo, ks: ks, ke: ke}
		return nil
	}
	ent := entry{line: y.lineNo, ks: ks, ke: ke, vs: vs, ve: ve, ps: y.parent[0], pe: y.parent[1]}
	return y.f(&ent)
}

// nestedLine handles a content line inside the section `cosmo:` that does not start in column 0.
func (y *yamlScan) nestedLine(pos, cs, ce int) *ConfigError {
	for i, c := range sub(y.b, pos, cs) {
		if c == '\t' {
			return cerr(ConfigBadSyntax, y.lineNo, pos+i, pos+i+1)
		}
	}
	indent := cs - pos
	if y.base < 0 {
		y.base = indent
	}
	if indent < y.base {
		return cerr(ConfigBadSyntax, y.lineNo, cs, ce)
	}
	if indent == y.base {
		return y.baseLine(cs, ce)
	}
	return y.blockLine(indent, cs, ce)
}

// line handles one content line [cs, ce) that starts its physical line at pos.
func (y *yamlScan) line(pos, cs, ce int) *ConfigError {
	top := cs == pos
	if top && string(sub(y.b, cs, ce)) == "---" {
		if y.seenContent || y.seenDoc {
			return cerr(ConfigBadSyntax, y.lineNo, cs, ce)
		}
		y.seenDoc = true
		return nil
	}
	y.seenContent = true
	if top {
		return y.topLine(cs, ce)
	}
	if !y.inCosmo {
		return nil
	}
	return y.nestedLine(pos, cs, ce)
}

// scanYAML scans the .yml text. It stops before the line stop when stop is not 0.
func scanYAML(text string, stop uint32, f sink) *ConfigError {
	y := &yamlScan{b: []byte(text), f: f, base: -1, blk: -1}
	b := y.b
	pos := 0
	for pos < len(b) {
		end := pos
		for end < len(b) && b[end] != '\n' {
			end++
		}
		next := end + 1
		lend := end
		if lend > pos && at(b, lend-1) == '\r' {
			lend--
		}
		y.lineNo++
		if stop != 0 && y.lineNo >= stop {
			return nil
		}
		cs := pos
		for cs < lend && isWS(at(b, cs)) {
			cs++
		}
		ce := contentEnd(b, cs, lend)
		if ce > cs {
			if e := y.line(pos, cs, ce); e != nil {
				return e
			}
		}
		pos = next
	}
	if y.pend != nil && stop == 0 {
		return y.pendErr(y.pend)
	}
	return nil
}

func hasBytePrefix(s, p []byte) bool { return len(s) >= len(p) && bytes.Equal(s[:len(p)], p) }

// envLine handles the trimmed, non-comment line [s, lend) of a .env file.
func envLine(b []byte, lineNo uint32, s, lend int, f sink) *ConfigError {
	if hasBytePrefix(sub(b, s, lend), []byte("export ")) {
		s += 7
		for s < lend && isWS(at(b, s)) {
			s++
		}
	}
	prefix := []byte(envPrefix)
	if !hasBytePrefix(sub(b, s, lend), prefix) {
		return nil
	}
	ks := s + len(prefix)
	eq := -1
	for i, c := range sub(b, s, lend) {
		if c == '=' {
			eq = s + i
			break
		}
	}
	if eq < 0 {
		return cerr(ConfigBadSyntax, lineNo, s, lend)
	}
	ke := eq
	for ke > ks && isWS(at(b, ke-1)) {
		ke--
	}
	vs, ve := eq+1, lend
	for vs < ve && isWS(at(b, vs)) {
		vs++
	}
	if ve-vs >= 1 && (at(b, vs) == '"' || at(b, vs) == '\'') {
		q := at(b, vs)
		if ve-vs < 2 || at(b, ve-1) != q {
			return cerr(ConfigBadSyntax, lineNo, vs, ve)
		}
		vs++
		ve--
	}
	return f(&entry{line: lineNo, ks: ks, ke: ke, vs: vs, ve: ve, env: true})
}

// scanEnv scans the text of a .env file.
func scanEnv(text string, stop uint32, f sink) *ConfigError {
	b := []byte(text)
	pos := 0
	var lineNo uint32
	for pos < len(b) {
		end := pos
		for end < len(b) && b[end] != '\n' {
			end++
		}
		next := end + 1
		lend := end
		if lend > pos && at(b, lend-1) == '\r' {
			lend--
		}
		lineNo++
		if stop != 0 && lineNo >= stop {
			return nil
		}
		s := pos
		for s < lend && isWS(at(b, s)) {
			s++
		}
		for lend > s && isWS(at(b, lend-1)) {
			lend--
		}
		if s < lend && at(b, s) != '#' {
			if e := envLine(b, lineNo, s, lend, f); e != nil {
				return e
			}
		}
		pos = next
	}
	return nil
}

func scanText(text string, env bool, stop uint32, f sink) *ConfigError {
	if env {
		return scanEnv(text, stop, f)
	}
	return scanYAML(text, stop, f)
}

// clampU32 converts a byte offset to uint32; an offset outside the range gives the nearest bound.
func clampU32(i int) uint32 {
	if i < 0 {
		return 0
	}
	if i > math.MaxUint32 {
		return math.MaxUint32
	}
	return uint32(i)
}
