# Worker notes COSMO-LANGUAGE-GAPS-ADA-1
- Plan: 8 names map to existing Ada names (doc rows); 16 new functions in new packages Settings_Calc (generic) and Settings_Info (generated from src/settings.rs KEYS by a script).
- Tests added to ada/tests/settings_tests.adb; then run check_language_functions --write.
- Done: calc+info packages, tests pass (20/20), gaps list shortened by 26, coverage rows added. Not run: whole gate.
