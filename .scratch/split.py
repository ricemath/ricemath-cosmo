"""Split the tested README examples of tests/doc_examples.rs into groups."""

import re
from pathlib import Path

p = "tests/doc_examples.rs"
s = Path(p).read_text()
s = s.replace("std::cell::RefCell", "core::cell::RefCell").replace(
    "Box<dyn std::error::Error>", "Box<dyn core::error::Error>"
)
a = s.index("/// The tested copies")
b = s.index("/// Split README.md")
body = s[a:b]
items = re.findall(r"        example!\(\{.*?\n        \}\),\n", body, re.DOTALL)
assert len(items) == 39, len(items)
n = 4
groups = (len(items) + n - 1) // n
calls = "".join(f"    all.extend(group_{k}());\n" for k in range(groups))
out = (
    "/// The tested copies of the README examples, in the order of README.md.\n"
    "fn tested_examples() -> Vec<(&'static str, String)> {\n"
    "    let mut all = Vec::new();\n" + calls + "    all\n}\n\n"
)
for k in range(groups):
    part = "".join(items[n * k : n * k + n])
    out += (
        f"/// Tested copies, part {k}.\n"
        f"fn group_{k}() -> Vec<(&'static str, String)> {{\n"
        f"    vec![\n{part}    ]\n}}\n\n"
    )
s = s[:a] + out + s[b:]
Path(p).write_text(s)
