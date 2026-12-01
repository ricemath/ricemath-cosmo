I will reproduce distance property case 1444 and check the integration acceptance rule against C6.
I will add a failing Rust unit regression before changing the implementation.
I will keep generated fixtures unchanged and run the configured project gate.
The named property generator and case inputs are absent; I requested them and added an analytic endpoint regression to expose the absolute budget independently.
The analytic x^3.5 regression fails the old rule at the 8-eps bound. I changed only the absolute tolerance factor from tol to machine epsilon and updated C6 to match; next I will run all consumers through the gate.
All eight focused integration tests pass with the tighter absolute clause; clippy and the lint checks also pass. The full gate is checking downstream Rust and C consumers without touching fixtures.
All workspace tests and fixture replays pass. The gate found one expected report change (inverse lookback f64 worst error improves); I refreshed the generated report and its matching documentation table before rerunning the gate.
The final implementation preserves the relative tolerance and replaces only the absolute budget with an epsilon budget; the named case 1444 regression still requires missing model/redshift inputs, and no substitute is labeled as that case.
The refreshed report matches the gate output, all workspace tests pass again, and the gate is now compiling and testing no_std mode. Fixtures still match their original MANIFEST.
Final verification: tools/gate.sh ended GATE GREEN, including no_std host and microcontroller builds and C checks; fixtures are unchanged. The acceptance fix, analytic regressions, C6, and generated report/docs are complete; the specifically requested case 1444 unit regression remains pending its unavailable model/redshift inputs.
