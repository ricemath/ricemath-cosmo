"""Plain-text gate check of .github/workflows/wheels.yml (standard library only).

Checks: the triggers are py-v* and workflow_dispatch only; a job `publish` needs the build job,
runs only on a py-v tag, uses environment pypi with the pyrmathcosmo URL, grants id-token: write
only there, checks the version against the tag and publishes with pypa/gh-action-pypi-publish;
every `uses:` line is pinned to a 40-hex commit with a version comment.
No file under .github/workflows may name a retired macOS runner (macos-13, macos-14).
Usage: check_wheels_publish.py [path]   or   check_wheels_publish.py --self-test
       check_wheels_publish.py --runners [dir]   (scan every workflow file of a folder)
       check_wheels_publish.py --version [root]  (python/pyproject.toml against Cargo.toml)
The Python package has the version of the crate: both `version` values must be equal.
"""

import re
import sys
import tomllib
from pathlib import Path

WORKFLOW = ".github/workflows/wheels.yml"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)(.*)$")
PIN = re.compile(r"^[\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-f]{40}$")
RETIRED = re.compile(r"macos-1[34]\b")
URL = "url: https://pypi.org/p/pyrmathcosmo"
OLD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
NEW_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"


def jobs(text: str) -> dict[str, list[str]]:
    """Map job id -> its block of lines (job ids are two-space-indented keys under `jobs:`)."""
    out: dict[str, list[str]] = {}
    current = None
    in_jobs = False
    for line in text.splitlines():
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if in_jobs and re.match(r"^\S", line):
            in_jobs = False
        if not in_jobs:
            continue
        match = re.match(r"^  ([A-Za-z_][\w-]*):\s*$", line)
        if match:
            current = match.group(1)
            out[current] = []
        elif current is not None:
            out[current].append(line)
    return out


def _extra_only(body: str) -> bool:
    """Return True when every artifact name of the job starts with extra-."""
    names = (
        re.findall(r"^\s+name: (.+?)\s*$", body.split("upload-artifact", 1)[1], re.MULTILINE)
        if "upload-artifact" in body
        else []
    )
    return bool(names) and all(n.startswith("extra-") for n in names)


def check_triggers(text: str) -> list[str]:
    """Check the `on:` block: py-v* tags and workflow_dispatch only, no v* tag."""
    errors = []
    on_block = text.split("\non:", 1)[1].split("\npermissions:", 1)[0] if "\non:" in text else ""
    tags = re.findall(r'tags:\s*\[\s*"([^"]+)"\s*\]', on_block)
    if tags != ["py-v*"]:
        errors.append(f"push tags must be exactly py-v* (found {tags!r})")
    if "workflow_dispatch" not in on_block:
        errors.append("workflow_dispatch trigger is missing")
    if re.search(r"\"v\*\"|'v\*'", on_block):
        errors.append("a v* tag trigger is still present")
    return errors


def check_publish(body: str, build_jobs: list[str]) -> list[str]:
    """Check the text of the `publish` job."""
    errors = []
    needs = re.search(r"^    needs:\s*(.+)$", body, re.MULTILINE)
    needed = re.findall(r"[\w-]+", needs.group(1)) if needs else []
    if not build_jobs or not set(build_jobs) <= set(needed):
        errors.append(f"publish must need the build jobs {build_jobs!r}")
    if "refs/tags/py-v" not in body or "startsWith(github.ref" not in body:
        errors.append("publish must run only when github.ref starts with refs/tags/py-v")
    if not re.search(r"^      name: pypi\s*$", body, re.MULTILINE):
        errors.append("publish environment must be pypi")
    if URL not in body:
        errors.append("publish environment url must be https://pypi.org/p/pyrmathcosmo")
    if "pypa/gh-action-pypi-publish@" not in body:
        errors.append("publish must use pypa/gh-action-pypi-publish")
    if "pyproject.toml" not in body or "${TAG#py-v}" not in body:
        errors.append("publish must check the version against the tag")
    if "id-token: write" not in body:
        errors.append("publish must have id-token: write")
    return errors


def check_pins(text: str) -> list[str]:
    """Check that every `uses:` line is pinned to a 40-hex commit with a version comment."""
    errors = []
    for lineno, line in enumerate(text.splitlines(), 1):
        match = USES.match(line)
        if not match:
            continue
        ref, comment = match.group(1), match.group(2)
        if not PIN.match(ref):
            errors.append(f"line {lineno}: uses is not pinned to a 40-hex commit: {ref}")
        elif not re.search(r"#\s*v\d", comment):
            errors.append(f"line {lineno}: uses has no version comment: {ref}")
    return errors


def check_known_bad_pins(text: str) -> list[str]:
    """Reject the pypa/gh-action-pypi-publish pin of a commit that does not exist upstream."""
    return [
        f"line {lineno}: pypa/gh-action-pypi-publish is pinned to a nonexistent commit; "
        "use 7245906f (v1.14.3)"
        for lineno, line in enumerate(text.splitlines(), 1)
        if OLD_PYPI_PIN in line
    ]


def check_runners(text: str) -> list[str]:
    """Check that no line names a retired macOS runner (macos-13, macos-14)."""
    return [
        f"line {lineno}: retired macOS runner (use macos-15-intel or macos-15): {line.strip()}"
        for lineno, line in enumerate(text.splitlines(), 1)
        if RETIRED.search(line)
    ]


def check_runner_files(folder: str) -> list[str]:
    """Check every workflow file of a folder for retired macOS runners."""
    errors = []
    for path in sorted([*Path(folder).glob("*.yml"), *Path(folder).glob("*.yaml")]):
        errors += [f"{path}: {e}" for e in check_runners(path.read_text(encoding="utf-8"))]
    return errors


def check_version(cargo: str, pyproject: str) -> list[str]:
    """Check that the version of pyproject.toml equals the version of the root Cargo.toml."""
    crate = tomllib.loads(cargo).get("package", {}).get("version")
    python = tomllib.loads(pyproject).get("project", {}).get("version")
    if crate is None or python is None:
        return [f"version is missing (Cargo.toml {crate!r}, python/pyproject.toml {python!r})"]
    if crate != python:
        return [f"python/pyproject.toml has version {python}, Cargo.toml has {crate}"]
    return []


def check_version_files(root: str) -> list[str]:
    """Check the versions of the two manifests of a repository folder."""
    return check_version(
        Path(root, "Cargo.toml").read_text(encoding="utf-8"),
        Path(root, "python/pyproject.toml").read_text(encoding="utf-8"),
    )


def check(text: str) -> list[str]:
    """Return the list of faults of one wheels.yml text (empty when it is good)."""
    errors = check_triggers(text)
    job_map = jobs(text)
    if "publish" not in job_map:
        errors.append("job publish is missing")
    else:
        # Artifacts named extra- are not published, so publish need not wait for their job.
        build_jobs = [
            job
            for job, lines in job_map.items()
            if job != "publish" and not _extra_only("\n".join(lines))
        ]
        errors += check_publish("\n".join(job_map["publish"]), build_jobs)
    errors += [
        f"job {job} must not have id-token"
        for job, lines in job_map.items()
        if job != "publish" and any("id-token" in line for line in lines)
    ]
    return errors + check_pins(text) + check_known_bad_pins(text) + check_runners(text)


GOOD = """name: wheels
on:
  push:
    tags: ["py-v*"]
  workflow_dispatch:
permissions:
  contents: read
jobs:
  wheels:
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
  publish:
    needs: wheels
    if: startsWith(github.ref, 'refs/tags/py-v')
    environment:
      name: pypi
      url: https://pypi.org/p/pyrmathcosmo
    permissions:
      id-token: write
      contents: read
    steps:
      - name: version
        env:
          TAG: ${{ github.ref_name }}
        run: |
          expected="${TAG#py-v}"
          grep -q "$expected" python/pyproject.toml
      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3
"""


def self_test() -> None:
    """Prove that the check passes a good file and fails the four bad ones."""
    assert check(GOOD) == [], check(GOOD)
    no_publish = GOOD.split("  publish:", maxsplit=1)[0]
    assert any("publish is missing" in e for e in check(no_publish))
    pin = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"
    assert any("not pinned" in e for e in check(GOOD.replace(pin, "actions/checkout@v7")))
    v_tag = GOOD.replace('tags: ["py-v*"]', 'tags: ["v*"]')
    assert any("py-v*" in e for e in check(v_tag))
    build_token = GOOD.replace(
        "  wheels:\n", "  wheels:\n    permissions:\n      id-token: write\n"
    )
    assert any("must not have id-token" in e for e in check(build_token))
    old = GOOD.replace("  wheels:\n", "  wheels:\n    runs-on: macos-13\n")
    assert any("retired macOS runner" in e for e in check(old))
    assert any("retired macOS runner" in e for e in check(old.replace("macos-13", "macos-14")))
    assert check(GOOD.replace("  wheels:\n", "  wheels:\n    runs-on: macos-15-intel\n")) == []
    bad_pin = GOOD.replace(NEW_PYPI_PIN, OLD_PYPI_PIN)
    bad = check(bad_pin)
    assert any("nonexistent commit" in e and "line " in e for e in bad), bad
    short = GOOD.replace(NEW_PYPI_PIN, "pypa/gh-action-pypi-publish@7245906")
    assert any("not pinned to a 40-hex" in e for e in check(short)), check(short)
    assert check(GOOD) == []
    cargo = '[package]\nversion = "1.2.3"\n[dependencies]\nlibm = { version = "9" }\n'
    same = '[project]\nversion = "1.2.3"\n'
    assert check_version(cargo, same) == []
    other = check_version(cargo, same.replace("1.2.3", "1.2.2"))
    assert any("has version 1.2.2" in e for e in other)
    assert any("missing" in e for e in check_version(cargo, "[project]\n"))
    assert any("missing" in e for e in check_version("[package]\n", same))
    print("check_wheels_publish self-test: ok")


def main(argv: list[str]) -> int:
    """Run the self-test or check one file; return the exit code."""
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if argv[1:2] == ["--runners"]:
        errors = check_runner_files(argv[2] if len(argv) > 2 else ".github/workflows")
        for error in errors:
            print(f"check_wheels_publish: {error}", file=sys.stderr)
        return 1 if errors else 0
    if argv[1:2] == ["--version"]:
        errors = check_version_files(argv[2] if len(argv) > 2 else ".")
        for error in errors:
            print(f"check_wheels_publish: {error}", file=sys.stderr)
        return 1 if errors else 0
    path = argv[1] if len(argv) > 1 else WORKFLOW
    errors = check(Path(path).read_text(encoding="utf-8"))
    for error in errors:
        print(f"check_wheels_publish: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
