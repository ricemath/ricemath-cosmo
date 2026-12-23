Read the repository plan and scope, then inspect the uncertainty implementation already on this branch.
Preserve the plain API and formulas, and use only the approved mathematical/reference sources.
Add or repair focused Rust checks before implementation changes; run the declared gate.
Record remaining limitations and measured test results without claiming unverified criteria.
The first focused test failed on the missing module, then passed with checked measurement and result types; next add model propagation.
Added measured-model constructors and an internal analytic dual-number evaluator; integration differentiates the defining integral and its endpoint, not the adaptive loop.
Added analytic derivatives for all 14 requested functions, PSD covariance validation, and input/corner warning checks; next compile wrappers and replay independent references.
Plain signature/result pin tests and initial uncertainty tests pass. Clippy found style issues in new internal math; refactoring without lint exceptions.
Independent mpmath generator is running; added replay tests, covariance rejection/singular cases, full-gradient checks, and each constructor/redshift lower-limit warning.
All 38 mpmath replay rows pass at 1e-9 relative tolerance, with no relaxed function tolerance. Added module specs and regenerated the scope table to include the new wrappers and distance curvature corners.
Independent replay, PSD validation, singular correlations, and input-limit tests pass in 0.25 seconds; completing all-function bit and Monte Carlo coverage next.
Added both-precision bit preservation for all 14 uncertain wrappers and fixed-seed Monte Carlo for five functions, with both sides of the curvature corner and one, several, and correlated uncertain inputs.
Fixed strict Python lint findings and the test macro type annotation; next run expanded Monte Carlo and document the public APIs.
Added root re-exports and a separate uncertainty section with side-by-side calls. Other language pages list only the new APIs as unavailable in those languages.
Monte Carlo passes on both sides of curvature zero for all five selected functions. Expanded f32 bit checks exposed a derivative-integral convergence failure at tiny redshift; fixing that rather than excluding the point.
Tiny-redshift failure came from cancellation between powers in model derivatives. Rewrote those analytic differences with expm1, preserving the underlying formulas and all plain code.
