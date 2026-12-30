# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S), the constants and the nodes of the integration rule, imported by `tools/oracle/gen_fixtures.py` |
| scipy (`scipy.integrate.quad`) | 1.16.3 | BSD-3-Clause | documentation | route X values; source not read |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| Hogg, D. W. (1999), Distance measures in cosmology | as published | not code | text | named by the plan as the source of the distance measures; not read for the seed (`read: none`) |
| Chevallier and Polarski (2001); Linder (2003) | as published | not code | text | the form `w(a) = w0 + wa (1 - a)`; not read for the seed (`read: none`) |
| The SI, CODATA 2018, IAU 2012 Resolution B2, IAU 2015 Resolution B2 | as published | not code | text | the standards of the constants of `src/constants.rs`; no text was read (`read: none`), the values are the numbers as they are commonly given |
<!-- parts -->

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

The Rust code is written new from the mathematical definitions (the Friedmann equation and the distance and
time integrals of a Friedmann-Lemaitre-Robertson-Walker model). No upstream code is ported.

`astropy.cosmology` (BSD-3-Clause, named by the plan as a source): no astropy code was read or copied for
this repository, and astropy was not installed where the fixtures were made. There is no independent
cosmology package among the validation routes of the seed. A later row may add a comparison with astropy
values when a session with that package makes them; that row adds astropy to the table above first.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of astropy while writing this repository. Nothing was downloaded.

## Citations

Each source that the crate names, with what was read. `none` in the Read column means that no source text was read.
The value does not mean a direct check against that text.

| Source | Read | Locator | Use |
|---|---|---|---|
| Hogg, D. W. (1999), *Distance measures in cosmology* | none | missing | The distance measures. |
| Chevallier and Polarski (2001); Linder (2003) | none | missing | The form `w(a) = w0 + wa (1 − a)`. |
| The SI, CODATA 2018, IAU 2012 Resolution B2, IAU 2015 Resolution B2, the IAU Julian year definition | none | none recorded in `src/constants.rs` | The constants, as commonly given. |
| mpmath 1.3.0, SciPy 1.16.3, NumPy 2.3.5 | none | route X values only; source not read | Reference tools for the tests. They are not ported code. |
| The Friedmann equation and the FLRW distance and time integrals | none | missing | The formulas of the crate. |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/release-ci.yml | 2026-12-20 | df8fada7bfd0d2a1db1da17ad87ca76667f0a3b75bec23892f6b36eb9f967a89 | docs/sources/ci-template/release-ci.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/wheels.yml | 2026-12-20 | 626d48c36c4c6a75f199252cea134537c4fbcc4270ebd422bc21bd75dbe2bc60 | docs/sources/ci-template/wheels.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/c-release.yml | 2026-12-20 | f35b66fda1878580f64a2296230483306b46e8f23689a9b72e1a2ab8f22b9a9d | docs/sources/ci-template/c-release.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-20 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://arxiv.org/pdf/astro-ph/9510117 | 2026-12-22 | 75240619e2b558d7a16dc16a5b1c26e9d145bc74a0e465813515740bb364e5e5 | not kept: docs/sources/arxiv-astro-ph-9510117.pdf |
| https://arxiv.org/pdf/astro-ph/9709112 | 2026-12-22 | 1d283b1a416be45c684eb18adf78983ced73b449e80ec3caed2897842e20fa59 | not kept: docs/sources/arxiv-astro-ph-9709112.pdf |

## Recombination fits (2026-12-22)

The supplied input records the arXiv non-exclusive licence, checked on 2026-12-22:
the documents may be read and cited; their text is not republished. Inspection of
the PDFs found no separate licence grant or contrary notice. The licence record
comes from the supplied input, not from a licence statement inside either PDF.
Only mathematical definitions and coefficients are used; no source code is ported.
The Cargo include list excludes `docs/sources/`, including both PDFs.

| Title | Address | Date | SHA256 | Terms | Use / direct locator |
|---|---|---|---|---|---|
| Hu and Sugiyama, Small Scale Cosmological Perturbations: An Analytic Approach | https://arxiv.org/pdf/astro-ph/9510117 | 2026-12-22 | 75240619e2b558d7a16dc16a5b1c26e9d145bc74a0e465813515740bb364e5e5 | arXiv non-exclusive; read and cite, no text republication | read: direct; Appendix E introduction (range and fixed assumptions), equation (E–1), all recombination coefficients |
| Eisenstein and Hu, Baryonic Features in the Matter Transfer Function | https://arxiv.org/pdf/astro-ph/9709112 | 2026-12-22 | 1d283b1a416be45c684eb18adf78983ced73b449e80ec3caed2897842e20fa59 | arXiv non-exclusive; read and cite, no text republication | read: direct; equation (4), all drag coefficients; section 3.3 (transfer-function range, not a separate drag accuracy guarantee) |


## Matter transfer functions (2026-12-22)

The Eisenstein and Hu document listed above is also used for the matter transfer
fits. Read directly: section 2 (temperature and h conventions), equations
(2)-(7), (10)-(12), (14)-(24), (26), (28)-(31), including their numerical
coefficients, and section 3.3 (calibrated parameter range). Section 2 following
(1) specifies power proportional to the primordial power law times T squared.
The same recorded terms and SHA256 apply; no paper text or tables are republished.
| https://arxiv.org/pdf/1807.06209 | 2026-12-24 | 8e172730faf07c9f4ff3fdcc7043f76ed67df6f76066d47df30d693025b6ce77 | not kept: docs/sources/arxiv-1807.06209.pdf |
| https://arxiv.org/pdf/1502.01589 | 2026-12-24 | f4726f0d78b1aada1f2511c8334574d9004acbc49ecb47a5aeb4629a2e1c6850 | not kept: docs/sources/arxiv-1502.01589.pdf |
| https://arxiv.org/pdf/1212.5226 | 2026-12-24 | 1c760e4040ccd0397124153a6b8897d1c6a6887cf0772b56df0145922e426133 | not kept: docs/sources/arxiv-1212.5226.pdf |
| https://arxiv.org/pdf/0804.2486 | 2026-12-25 | ac8386155a7652754b9a72d651cb9471adb2a9e72ee186c30652b7b9bd9bbe4f | not kept: docs/sources/arxiv-0804.2486.pdf |
| https://arxiv.org/pdf/1402.7073 | 2026-12-25 | 84a51478d8b2ff4430fbeba665c83e6a830906839993663ddb7c97cb55fd0242 | not kept: docs/sources/arxiv-1402.7073.pdf |
| https://arxiv.org/pdf/0803.2706 | 2026-12-25 | 0adfb248b249c8a57ebeaac2df3e05700cba64025cb9417b02345dcaf4aabcba | not kept: docs/sources/arxiv-0803.2706.pdf |
| https://arxiv.org/pdf/astro-ph/9710107 | 2026-12-25 | d7143df38010174cc98eff2655e11f61ef2e82a5ef126c6d09b9bf8d6c95e90b | not kept: docs/sources/arxiv-astro-ph-9710107.pdf |
| https://arxiv.org/pdf/astro-ph/9611107 | 2026-12-25 | a5847011c47580d6e0a2df3eb0e4a809ed42387cbda6d507277b1c068648bbc4 | not kept: docs/sources/arxiv-astro-ph-9611107.pdf |
| https://arxiv.org/pdf/astro-ph/9905116 | 2026-12-26 | 8e100249e7179dc686be105f84217d48b7b8101add14e8fa85d4020e55d9957a | not kept: docs/sources/hogg1999/astro-ph-9905116.pdf |
