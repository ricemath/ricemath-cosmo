#!/usr/bin/env python3
"""Plain-text gate check of .github/workflows/wheels.yml (standard library only).

Checks: the triggers are py-v* and workflow_dispatch only; a job `publish` needs the build job,
runs only on a py-v tag, uses environment pypi with the pyrmathcosmo URL, grants id-token: write
only there, checks the version against the tag and publishes with pypa/gh-action-pypi-publish;
every `uses:` line is pinned to a 40-hex commit with a version comment.
Usage: check_wheels_publish.py [path]   or   check_wheels_publish.py --self-test
"""
import re
import sys

WORKFLOW = ".github/workflows/wheels.yml"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)(.*)$")
PIN = re.compile(r"^[\w.-]+/[\w.-]+(?:/[\w./-]+)?@[0-9a-f]{40}$")


def jobs(text):
    """Map job id -> its block of lines (job ids are two-space-indented keys under `jobs:`)."""
    out, current, in_jobs = {}, None, False
    for line in text.splitlines():
        if re.match(r"^jobs:\s*$", line):
            in_jobs = True
            continue
        if in_jobs and re.match(r"^\S", line):
            in_jobs = False
        if not in_jobs:
            continue
        m = re.match(r"^  ([A-Za-z_][\w-]*):\s*$", line)
        if m:
            current = m.group(1)
            out[current] = []
        elif current is not None:
            out[current].append(line)
    return out


def check(text):
    errors = []
    on_block = text.split("\non:", 1)[1].split("\npermissions:", 1)[0] if "\non:" in text else ""
    tags = re.findall(r'tags:\s*\[\s*"([^"]+)"\s*\]', on_block)
    if tags != ["py-v*"]:
        errors.append("push tags must be exactly py-v* (found %r)" % tags)
    if "workflow_dispatch" not in on_block:
        errors.append("workflow_dispatch trigger is missing")
    if re.search(r'"v\*"|\'v\*\'', on_block):
        errors.append("a v* tag trigger is still present")

    job_map = jobs(text)
    if "publish" not in job_map:
        errors.append("job publish is missing")
    else:
        body = "\n".join(job_map["publish"])
        build_jobs = [j for j in job_map if j != "publish"]
        needs = re.search(r"^    needs:\s*(.+)$", body, re.M)
        needed = re.findall(r"[\w-]+", needs.group(1)) if needs else []
        if not build_jobs or not set(build_jobs) <= set(needed):
            errors.append("publish must need the build jobs %r" % build_jobs)
        if "refs/tags/py-v" not in body or "startsWith(github.ref" not in body:
            errors.append("publish must run only when github.ref starts with refs/tags/py-v")
        if not re.search(r"^      name: pypi\s*$", body, re.M):
            errors.append("publish environment must be pypi")
        if "url: https://pypi.org/p/pyrmathcosmo" not in body:
            errors.append("publish environment url must be https://pypi.org/p/pyrmathcosmo")
        if "pypa/gh-action-pypi-publish@" not in body:
            errors.append("publish must use pypa/gh-action-pypi-publish")
        if "pyproject.toml" not in body or "${TAG#py-v}" not in body:
            errors.append("publish must check the version against the tag")

    for job, lines in job_map.items():
        if job != "publish" and any("id-token" in line for line in lines):
            errors.append("job %s must not have id-token" % job)
    if "publish" in job_map and not any("id-token: write" in line for line in job_map["publish"]):
        errors.append("publish must have id-token: write")

    for lineno, line in enumerate(text.splitlines(), 1):
        m = USES.match(line)
        if not m:
            continue
        ref, comment = m.group(1), m.group(2)
        if not PIN.match(ref):
            errors.append("line %d: uses is not pinned to a 40-hex commit: %s" % (lineno, ref))
        elif not re.search(r"#\s*v\d", comment):
            errors.append("line %d: uses has no version comment: %s" % (lineno, ref))
    return errors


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
      - uses: pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b # v1.14.3
"""


def self_test():
    assert check(GOOD) == [], check(GOOD)
    no_publish = GOOD.split("  publish:")[0]
    assert any("publish is missing" in e for e in check(no_publish))
    unpinned = GOOD.replace("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "actions/checkout@v7")
    assert any("not pinned" in e for e in check(unpinned))
    v_tag = GOOD.replace('tags: ["py-v*"]', 'tags: ["v*"]')
    assert any("py-v*" in e for e in check(v_tag))
    print("check_wheels_publish self-test: ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    path = argv[1] if len(argv) > 1 else WORKFLOW
    with open(path, encoding="utf-8") as handle:
        errors = check(handle.read())
    for error in errors:
        print("check_wheels_publish: %s" % error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
