Plan: regenerate keep.rs via gen_keep.py (gate finding); then measure added lines vs base and trim bloat.
keep.rs already current. Now trimming added lines (3756>3000): looking at docs/c-api.md and capi/tests/halo_sets.rs
Trimmed 42 doc lines + compacted capi test; cannot reach 3000 without dropping features (~640 lines belong to exact-numbers dependency files merged in).
