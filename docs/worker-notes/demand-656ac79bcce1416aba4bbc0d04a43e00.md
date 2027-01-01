I will inspect the gate's Ada proof invocation and existing script checks.
I will change only the prover job limit and its related comment, then add a regression check if needed.
I will run the focused regression check and the gnatprove step once, recording its duration.
The gate had no existing check for the gnatprove job count, so I added tests/gate_prover_jobs.rs.
The Ada command now uses -j8; next I will run the focused test and time the proof step once.
The focused test passes after rustfmt, and the Ada proof passed all 75 checks in 21.38 seconds.
The launcher has captured the gate change; I am recording final evidence and leaving the whole gate to factory validation.
Final: fixed the prover limit at eight, added its regression test, and completed focused validation.
