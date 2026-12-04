"""Check CITATION.cff and .zenodo.json. Usage: python3 -I tools/check_release_files.py [DIR]
Standard library only. Owner fields (orcid, doi, date-released, publication_date) must stay empty."""
import json
import re
import sys
from pathlib import Path

LICENSE = "MIT OR Apache-2.0"


def cff_value(text, key):
    """Top-level scalar `key: value` of the CFF text; None when absent."""
    m = re.search(rf"^{re.escape(key)}:[ \t]*(.*?)[ \t]*$", text, re.M)
    if m is None:
        return None
    v = m.group(1)
    if len(v) >= 2 and v[0] == v[-1] and v[0] in "\"'":
        v = v[1:-1]
    return v


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent
    errors = []
    cff = (root / "CITATION.cff").read_text(encoding="utf-8")
    if cff_value(cff, "cff-version") != "1.2.0":
        errors.append("CITATION.cff: cff-version must be 1.2.0")
    title = cff_value(cff, "title")
    if not title:
        errors.append("CITATION.cff: title is missing")
    if cff_value(cff, "license") != LICENSE:
        errors.append(f"CITATION.cff: license must be {LICENSE}")
    for key in ("doi", "date-released"):
        if cff_value(cff, key) not in (None, ""):
            errors.append(f"CITATION.cff: {key} must be absent or empty")
    if re.search(r"^\s*(-\s+)?orcid:[ \t]*[^\s\"'#]", cff, re.M) or re.search(r"^\s*(-\s+)?orcid:[ \t]*[\"'][^\"']", cff, re.M):
        errors.append("CITATION.cff: orcid must be absent or empty")
    try:
        z = json.loads((root / ".zenodo.json").read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        z = None
        errors.append(f".zenodo.json: does not parse as JSON: {e}")
    if isinstance(z, dict):
        if z.get("title") != title:
            errors.append(".zenodo.json: title must equal the title of CITATION.cff")
        if z.get("license") != LICENSE:
            errors.append(f".zenodo.json: license must be {LICENSE}")
        for key in ("doi", "publication_date"):
            if z.get(key, "") != "":
                errors.append(f".zenodo.json: {key} must be empty")
        for c in z.get("creators", []):
            if c.get("orcid", "") != "":
                errors.append(".zenodo.json: creator orcid must be empty")
    elif z is not None:
        errors.append(".zenodo.json: top level must be an object")
    for e in errors:
        print(f"gate: ERROR: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
