# COSMO-EXCEL-4 functions.json, manifest, runtime, build

Intent: finish the Excel add-in metadata, manifest, shared runtime page, and build so gate steps (a), (d), and (f) pass. Owner R6(i): register every @customfunction a user can call, including MODEL; leave out Reserved ABI members. Count follows that rule, not the packet's 36.

Plan: read excel/ sources, gate steps, and existing tests first; then fix addin.mjs, register.ts, functions.html, manifest.xml, functions.json, and addin.test.ts only if they fail the criteria. Run the Node tests and tools/gate.sh.
