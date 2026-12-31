Implement Python number forms from the existing metadata and C API.
Read repository rules, preserve plain float behavior, and use generated wrappers.
Add focused dispatch, coverage, and edge-case tests; run relevant gate steps only.
Confirmed table and C ratio exports; implementing shared generated metadata and backend-neutral checked dispatch.
Built the C library offline; first dispatch tests pass (3 tests). Expanding generated example coverage and f32 overflow checks next.
Shared dispatch now preserves uncertain overloads; baseline unwrapped calls accept bool and round the large integer, confirming the new checks change observable behavior.
Generated example and edge tests pass (70 with uncertainty tests). Checking generator reproducibility, lint, and the plain fixture transcript now.
