"""Add the two Hubble scale `_propagate` entries (7 inputs) to docs/c-api.md."""
import re

hdr = open("capi/include/ricemath_cosmo_uncertain.h").read()
hs = open("docs/c-api.md").read()
lst = "`h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`"
rows, secs = [], []
for name in ("hubble_time", "hubble_distance"):
    if "### %s_propagate" % name in hs:
        raise SystemExit("already present")
    rows.append(
        "| [`rm_cosmo_%s_propagate`](#%s_propagate-rm_cosmo_%s_propagate) | 7 numbers: %s |"
        % (name, name, name, lst)
    )
    sig = re.search(r"^int32_t rm_cosmo_%s_propagate\(.*$" % name, hdr, re.M).group(0)
    sig32 = re.search(r"^int32_t rm_cosmo_%s_propagate_f32\(.*$" % name, hdr, re.M).group(0)
    secs += [
        "### %s_propagate (`rm_cosmo_%s_propagate`)" % (name, name),
        "",
        "**In plain words:** Tells you the value with its uncertainty.",
        "",
        "**Call:**",
        "",
        "```c",
        sig,
        sig32,
        "```",
        "",
        "**Inputs:** `value` and `std_dev` hold 7 numbers in this order: %s. `corr` is 7 x 7 in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, 7 numbers) and `detail` may be `NULL`." % lst,
        "",
        "**Result:** The plain result of `rm_cosmo_%s`, its standard deviation, a note, and optionally the partial derivative for each input. Only `h0` has a derivative that is not zero. The `_f32` call takes and writes `float`." % name,
        "",
        "**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.",
        "",
        "**Method:** The chain rule on one divided by `h0`, with the checks of the other model calls. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`.",
        "",
    ]
first = hs.index("\n### ", hs.index("## Uncertainty propagation"))
tbl_end = hs.rindex("\n", 0, first - 1)
hs = hs[:tbl_end] + "\n" + "\n".join(rows) + hs[tbl_end:]
i = hs.index("\n## The model: `rm_cosmo_params`")
hs = hs[: i + 1] + "\n".join(secs) + "\n" + hs[i + 1 :]
toks = {"hubble_time_propagate", "hubble_distance_propagate"}
m = re.search(r"^Not in this language:.*$", hs, re.M)
head, names = m.group(0).split(":", 1)
keep = [t for t in re.split(r",\s*", names.strip()) if t not in toks]
hs = hs.replace(m.group(0), head + ": " + ", ".join(keep))
open("docs/c-api.md", "w").write(hs)
