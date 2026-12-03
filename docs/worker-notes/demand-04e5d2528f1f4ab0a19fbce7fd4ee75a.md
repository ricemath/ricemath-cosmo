Plan: add C exports for particle_horizon, sound_horizon, comoving_volume_between (capi/src/lib.rs, header, docs/c-api.md, smoke.c), then 17 rows in the Perl table, POD, MANIFEST, perl/t/03-part3.t.
- Done: C exports, header, docs, smoke checks; capi builds (cargo --offline, full path ~/.cargo/bin/cargo). Perl table, POD, MANIFEST, t/03-part3.t written.
- Blocked: running perl/prove needs approval here, so no test ran and the __DATA__ reference bits of t/03-part3.t are empty.
- Next (owner/next run): run `perl -Iperl/lib docs/worker-notes/gen.pl` (prints the bits per function from the C library), paste into __DATA__, run tools/gate.sh (perltidy not installed here; the long table row for angular_diameter_distance_between may need perltidy formatting).
