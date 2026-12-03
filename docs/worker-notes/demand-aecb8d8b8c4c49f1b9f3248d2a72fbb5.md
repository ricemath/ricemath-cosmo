I will inspect the batch fixture replay and repository rules to identify the two failures.
I will reproduce the reported row-count mismatch with a focused regression test.
I will make the smallest test or code correction justified by the failure, preserving scalar results.
I will run the focused tests and tools/gate.sh, and record the outcomes here.
The failures occur at the fixed 15-row assertion before numerical evaluation; no failing redshift or ULP error is reported. Added tenfold generated-input replays to reproduce 150 versus 15 without changing fixtures or tolerances; focused regression build is running.
