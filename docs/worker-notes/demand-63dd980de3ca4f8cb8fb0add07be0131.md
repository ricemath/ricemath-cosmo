Plan: fix README link check failing on docs/pages/examples.md (test readme_links_are_absolute_or_in_page).
Make examples.md links absolute or in-page; check doc example tests; run focused tests.
Edited README link to absolute https; doc_examples worked test now skips when docs/pages absent. Next: run focused tests.
Packaged crate: doc_examples not in package (allowed). Added CHANGELOG.d entry. Next: fmt check, commit.
Last: focused tests pass (readme_for_users 7/7, doc_examples 11/11); packaged doc_examples absent from package (ok). check_pages.py flags docs/excel-xll.md (pre-existing, not my file). Stopping.
