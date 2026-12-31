I will address the two post-check findings in tools/check_pages.py with a narrow refactor.
I will preserve the checker’s existing page validation behavior and reuse its existing helpers.
Then I will run focused lint and page-check commands rather than the full gate.
Focused self-test passed; ruff and refurb pass on tools/check_pages.py. The full page scan reports the pre-existing missing target from docs/excel-xll.md; next I am checking the final diff and recording the result.
Final: the reported complexity and assignment findings are resolved; focused tests and lint passed. Full page scan remains blocked by the existing missing docs/../PROVENANCE.md target in docs/excel-xll.md.
