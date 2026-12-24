"""Insert the `## Uncertainty propagation` section into docs/c-api.md.

Reads the exports of capi/src/lib.rs and the declarations of the optional header, adds one
section for each `_propagate` function and removes those names from the
`Not in this language:` line. Run from the repository root. A second run changes nothing.
"""
import re

src = open("capi/src/lib.rs").read()
hdr = open("capi/include/ricemath_cosmo_uncertain.h").read()
ents = re.findall(
    r"export_propagate(_plain)?!\(rm_cosmo_(\w+?)_propagate \|[^\[]*?, (\d+), \[([^\]]*)\]\);", src
)
hs = open("docs/c-api.md").read()
if "\n## Uncertainty propagation" in hs:
    raise SystemExit("already present")
out = [
    "## Uncertainty propagation",
    "",
    "The optional header `ricemath_cosmo_uncertain.h` declares a `_propagate` call for each function below, in `double` and in `_f32` form (`rm_cosmo_<name>_propagate` and `rm_cosmo_<name>_propagate_f32`). Each call takes the real inputs in plain argument order as the array `value`, a matching array `std_dev` (0 marks an exact input), and an optional row-major correlation matrix `corr` (`NULL` means independent inputs).",
    "",
    "Every call writes `*out_value` (the plain result, bit for bit), `*out_std_dev`, `*out_note` (0, `RM_COSMO_NOTE_NEAR_LIMIT` or `RM_COSMO_NOTE_UNAVAILABLE`; read the text with `rm_cosmo_note_text`) and, when `out_grad` is not `NULL`, every partial derivative, also for exact inputs. A call that gives a note returns status 0, so check `*out_note` after each call. The statuses 1 to 6 are those of the plain call. Status 7 `RM_COSMO_BAD_STD_DEV` and status 8 `RM_COSMO_BAD_CORRELATION` name the field `std_dev` or `corr` in the detail, and status 9 `RM_COSMO_UNAVAILABLE` means that no output is valid. With any status other than 0, no result buffer changes. The result is a first-order linear estimate.",
    "",
    "A function with a model takes the seven real fields of the model first: `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`; `params` gives only `kind` and `dark_energy`. The next arguments follow in plain order.",
    "",
    "| Function | Inputs in `value` |",
    "| --- | --- |",
]
secs = []
done = set()
for plain, name, n, args in ents:
    a = [x.strip().strip('"') for x in args.split(",")]
    n = int(n)
    ins = (["h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa"] + a) if n == len(a) + 7 else a
    lst = ", ".join("`%s`" % x for x in ins)
    done.add(name + "_propagate")
    out.append(
        "| [`rm_cosmo_%s_propagate`](#%s_propagate-rm_cosmo_%s_propagate) | %d numbers: %s |"
        % (name, name, name, n, lst)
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
        "**Inputs:** `value` and `std_dev` hold %d numbers in this order: %s. `corr` is %d x %d in row-major order, or `NULL`. `out_value`, `out_std_dev` and `out_note` are not null; `out_grad` (row-major, %d numbers) and `detail` may be `NULL`." % (n, lst, n, n, n),
        "",
        "**Result:** The plain result of `rm_cosmo_%s`, its standard deviation, a note, and optionally the partial derivative for each input. The `_f32` call takes and writes `float`." % name,
        "",
        "**It fails when:** A nominal input fails the plain call (status 1 to 6), a standard deviation is negative, infinite or not a number (status 7), `corr` is not a valid correlation matrix (status 8), or no output is valid (status 9). A required pointer is `NULL`. No result buffer changes.",
        "",
        "**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval that leaves an input limit gives the note `RM_COSMO_NOTE_NEAR_LIMIT`; an unavailable result gives `RM_COSMO_NOTE_UNAVAILABLE` with a reason.",
        "",
    ]
sec = "\n".join(out) + "\n\n" + "\n".join(secs) + "\n"
i = hs.index("\n## The model: `rm_cosmo_params`")
hs = hs[: i + 1] + sec + hs[i + 1 :]
m = re.search(r"^Not in this language:.*$", hs, re.M)
line = m.group(0)
head, names = line.split(":", 1)
toks = [t.strip() for t in re.split(r",\s*", names.strip())]
toks = [t for t in toks if t not in done]
hs = hs.replace(line, head + ": " + ", ".join(toks))
open("docs/c-api.md", "w").write(hs)
print(len(ents), len(done))
