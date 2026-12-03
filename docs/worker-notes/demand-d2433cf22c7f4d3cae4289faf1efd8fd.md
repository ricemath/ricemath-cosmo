Fix post-check findings in tools/oracle/gen_fixtures.py: pyright type forms (Mp alias for mpf), best_d None, _Sheet.order type, Rounder lambda, refurb FURB113/FURB123.
Updated the gen_fixtures.py sha256 line in tests/fixtures/MANIFEST (rule R2). ruff clean, tools/gate.sh GATE GREEN.
Not done: bloat budget (funcs 23 over 12) - helper functions from the earlier split remain.
