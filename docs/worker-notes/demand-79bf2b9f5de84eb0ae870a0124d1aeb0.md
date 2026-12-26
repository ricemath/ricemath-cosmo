Plan: reset Ada docs to base (Ada moved to COSMO-SETTINGS-IN-ADA), remove all nolint in go/ (lint baseline 0).
Done: docs/ada.md back to base; ada/ was already at base.
Done: split parseKV, scanYAML, scanEnv, valueOf, putValue; default arms for slot switches; no nolint left.
Checks: golangci-lint run in go/ -> 0 issues; go test . ok; tools/lint/check_lints.py ok.
