# Register of sources and methods

Every public function shows where its method comes from and how it works inside. The same form is used in every ricemath library.

- `works.toml`: one table per work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no". It proves publication data, not that anyone read the work.
- `functions.toml`: one table per public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind` (published, textbook, derived, definition, algorithm, constants, same-as), `method` = `docs/methods/<module>.md#<heading>`, `refs` (a list of `work`, `locator`, `read`, `via`, `role`) and `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `differs` (optional, in a ref) = how the code differs from the formula or value at the locator; the code is not changed. `role` is formula, algorithm, constants, range or see-also. A same-as entry has `of` = the plain function and no refs.
- `docs/methods/<module>.md`: a section per function that is not same-as: what it calculates, the equation, the steps of the code, the range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete. `first-gaps.txt` holds the names at the start and only gets shorter.

A function is complete when it is `definition` or `derived` with its section (a full derivation from stated starting equations; a `constants` ref that no one read keeps it open), or has one ref with a locator and `read` direct or via, or is same-as a complete function. Fitted coefficients cannot be derived. A work that no one read has `read: none` and `locator: "missing"`.

`python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, a Sources line in `docs/pages/functions.md` and one README line. `--check` fails with the name and what to write.
