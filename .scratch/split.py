import re
p = "tests/doc_examples.rs"
s = open(p).read()
s = s.replace("std::cell::RefCell", "core::cell::RefCell").replace("Box<dyn std::error::Error>", "Box<dyn core::error::Error>")
a = s.index("/// The tested copies")
b = s.index("/// Split README.md")
body = s[a:b]
items = re.findall(r"        example!\(\{.*?\n        \}\),\n", body, re.S)
assert len(items) == 39, len(items)
n = 4
groups = (len(items) + n - 1) // n
calls = "".join("    all.extend(group_%d());\n" % k for k in range(groups))
out = "/// The tested copies of the README examples, in the order of README.md.\nfn tested_examples() -> Vec<(&'static str, String)> {\n    let mut all = Vec::new();\n" + calls + "    all\n}\n\n"
for k in range(groups):
    out += "/// Tested copies, part %d.\nfn group_%d() -> Vec<(&'static str, String)> {\n    vec![\n%s    ]\n}\n\n" % (k, k, "".join(items[n * k:n * k + n]))
s = s[:a] + out + s[b:]
open(p, "w").write(s)
