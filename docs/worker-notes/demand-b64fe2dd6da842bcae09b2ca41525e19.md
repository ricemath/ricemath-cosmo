Will read project contracts and existing validation helpers, then add edge-input coverage for both float types.
Will preserve fixture results and limit source edits to documented edge behavior or minimal bug fixes.
Will run the focused Rust test and the project gate; the launcher handles commits.
Read contracts; CodeGraph has zero indexed files, so direct source reads are required. Next: build the shared edge harness.
