I will address the two post-check findings in tools/check_pages.py with a narrow refactor.
I will preserve the checker’s existing page validation behavior and reuse its existing helpers.
Then I will run focused lint and page-check commands rather than the full gate.
