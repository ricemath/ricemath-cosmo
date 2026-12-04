"""Check CITATION.cff and .zenodo.json. Usage: python3 -I tools/check_release_files.py [DIR]
Standard library only. Owner fields (orcid, doi, date-released, publication_date) must stay empty."""
import json
import re
import sys
from pathlib import Path

LICENSE = "MIT OR Apache-2.0"
ORCID_FILLED = re.compile(
    r"^\s*(-\s+)?orcid:[ \t]*([^\s\"'#]|[\"'][^\"'])", re.MULTILINE
)


def cff_value(text, key):
    """Top-level scalar `key: value` of the CFF text; None when absent."""
    m = re.search(rf"^{re.escape(key)}:[ \t]*(.*?)[ \t]*$", text, re.MULTILINE)
    if m is None:
        return None
    v = m.group(1)
    if len(v) >= 2 and v[0] == v[-1] and v[0] in "\"'":
        v = v[1:-1]
    return v


def check_cff(cff):
    """Return (errors, title) for the CITATION.cff text."""
    errors = []
    if cff_value(cff, "cff-version") != "1.2.0":
        errors.append("CITATION.cff: cff-version must be 1.2.0")
    title = cff_value(cff, "title")
    if not title:
        errors.append("CITATION.cff: title is missing")
    if cff_value(cff, "license") != LICENSE:
        errors.append(f"CITATION.cff: license must be {LICENSE}")
    errors += [
        f"CITATION.cff: {key} must be absent or empty"
        for key in ("doi", "date-released")
        if cff_value(cff, key) not in (None, "")
    ]
    if ORCID_FILLED.search(cff):
        errors.append("CITATION.cff: orcid must be absent or empty")
    return errors, title


def check_zenodo(z, title):
    """Return the errors of the parsed .zenodo.json value."""
    if not isinstance(z, dict):
        return [".zenodo.json: top level must be an object"]
    errors = []
    if z.get("title") != title:
        errors.append(".zenodo.json: title must equal the title of CITATION.cff")
    if z.get("license") != LICENSE:
        errors.append(f".zenodo.json: license must be {LICENSE}")
    errors += [
        f".zenodo.json: {key} must be empty"
        for key in ("doi", "publication_date")
        if z.get(key, "") != ""
    ]
    if any(c.get("orcid", "") != "" for c in z.get("creators", [])):
        errors.append(".zenodo.json: creator orcid must be empty")
    return errors


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
    errors, title = check_cff((root / "CITATION.cff").read_text(encoding="utf-8"))
    try:
        z = json.loads((root / ".zenodo.json").read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        errors.append(f".zenodo.json: does not parse as JSON: {e}")
    else:
        errors += check_zenodo(z, title)
    for e in errors:
        print(f"gate: ERROR: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
