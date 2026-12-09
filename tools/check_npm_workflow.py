"""Gate check of .github/workflows/npm.yml (standard library only).

Rules:
- the tag pattern is npm-v*;
- every `npm publish` line without --dry-run sits in a job that runs only on a npm-v tag
  (its job `if:` names github.ref_type == 'tag' and startsWith(github.ref_name, 'npm-v'))
  and that job has `environment: npm`;
- the workflow has a tag/version check: the tag must equal npm-v plus the version of
  wasm/js/package.json;
- every `uses:` line is pinned by a 40-character commit sha.

The file has a fixed layout (jobs at 2 spaces, job keys at 4 spaces), so the check reads lines;
no YAML parser is needed.
Usage: check_npm_workflow.py FILE   or   check_npm_workflow.py --self-test
"""

import re
import sys

TAG_PATTERN = "npm-v*"
PUBLISH = re.compile(r"\bnpm publish\b")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_PIN = re.compile(r"@[0-9a-f]{40}$")
TAG_LIST = re.compile(r"^\s*tags:\s*\[(.*)\]\s*$")
VERSION_CHECK = re.compile(r"npm-v\$\{?\w+\}?")
TAG_CONDITION = "github.ref_type == 'tag'"
TAG_PREFIX_CONDITION = "startsWith(github.ref_name, 'npm-v')"


def jobs_of(lines):
    """Return the job name owning each line (None outside the jobs section)."""
    owner = [None] * len(lines)
    current = None
    in_jobs = False
    for i, line in enumerate(lines):
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith(" "):
            in_jobs = False
        if not in_jobs:
            continue
        m = JOB.match(line)
        if m:
            current = m.group(1)
        owner[i] = current
    return owner


def job_field(lines, owner, job, key):
    """Return (line number, value) of a job-level key, or (None, None)."""
    pattern = re.compile(rf"^    {key}:\s*(.*?)\s*$")
    for i, line in enumerate(lines):
        if owner[i] == job:
            m = pattern.match(line)
            if m:
                return i + 1, m.group(1)
    return None, None


def check(text):
    """Return a list of (line number, message) for the workflow text."""
    lines = text.splitlines()
    owner = jobs_of(lines)
    errors = []

    tag_ok = False
    tag_line = 1
    for i, line in enumerate(lines, 1):
        m = TAG_LIST.match(line)
        if m:
            tag_line = i
            items = [x.strip().strip("'\"") for x in m.group(1).split(",")]
            tag_ok = TAG_PATTERN in items
            break
    if not tag_ok:
        errors.append((tag_line, f"tag pattern is not {TAG_PATTERN} (on.push.tags)"))

    for i, line in enumerate(lines, 1):
        if line.lstrip().startswith("#") or not PUBLISH.search(line):
            continue
        if "--dry-run" in line:
            continue
        job = owner[i - 1]
        _, env = job_field(lines, owner, job, "environment")
        if env != "npm":
            errors.append((i, f"npm publish without --dry-run in job {job} has no environment: npm"))
        _, cond = job_field(lines, owner, job, "if")
        if cond is None or TAG_CONDITION not in cond or TAG_PREFIX_CONDITION not in cond:
            errors.append(
                (i, f"npm publish without --dry-run can run on workflow_dispatch: "
                    f"job {job} has no npm-v tag condition")
            )

    if not any(VERSION_CHECK.search(line) for line in lines) or not any(
        "package.json" in line for line in lines
    ):
        errors.append((tag_line, "tag/version check is missing: the tag must equal "
                                 "npm-v plus the version of wasm/js/package.json"))

    for i, line in enumerate(lines, 1):
        m = USES.match(line)
        if m and not SHA_PIN.search(m.group(1)):
            errors.append((i, f"action {m.group(1)} is not pinned by a 40-character commit sha"))
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          version=$(node -p 'require("./wasm/js/package.json").version')
          [ "$TAG" = "npm-v$version" ]
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-latest
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""

# Each case: (text to replace, replacement, expected message part).
MUTANTS = [
    ("publish:\n    needs: build\n    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
     "publish:\n    needs: build\n",
     "can run on workflow_dispatch"),
    ("    environment: npm\n", "",
     "has no environment: npm"),
    ("tags: ['npm-v*']", "tags: ['v*']",
     "tag pattern is not npm-v*"),
    ('[ "$TAG" = "npm-v$version" ]', '[ "$TAG" = "$version" ]',
     "tag/version check is missing"),
    ("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
     "actions/checkout@v4",
     "not pinned by a 40-character commit sha"),
    ("run: npm publish --dry-run --access public", "run: npm publish --access public",
     "can run on workflow_dispatch"),
]


def self_test():
    failures = []
    good_errors = check(GOOD)
    if good_errors:
        failures.append(f"good file reported errors: {good_errors}")
    for old, new, expected in MUTANTS:
        if GOOD.count(old) != 1:
            failures.append(f"self-test case does not match the good file once: {old!r}")
            continue
        errors = check(GOOD.replace(old, new))
        if not any(expected in msg for _, msg in errors):
            failures.append(f"case {expected!r} not reported, got {errors}")
    for failure in failures:
        print(f"check_npm_workflow self-test: FAIL: {failure}", file=sys.stderr)
    if failures:
        return 1
    print(f"check_npm_workflow self-test: {len(MUTANTS)} failure cases and 1 good file: ok")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | check_npm_workflow.py --self-test", file=sys.stderr)
        return 2
    path = argv[1]
    with open(path, encoding="utf-8") as f:
        text = f.read()
    errors = check(text)
    for line, message in errors:
        print(f"{path}:{line}: {message}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
