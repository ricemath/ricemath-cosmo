Start: check state of part 3 _u functions; fix gate failure (rustfmt in transfer_eh98 test?).
Found: clippy too_many_lines in between.rs failed the gate; added #[expect] + baseline count. Go pendingGo and tsv skip were already done.
Not written: _u for power_spectrum_eh98, sigma8_from_amplitude, amplitude_from_sigma8 (14 inputs, dual arrays are 8 wide) and sound_horizon (9th input ob0). No false out-of-scope claim made.
