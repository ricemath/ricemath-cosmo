I will inspect the task's two workflow references and the changelog, after reading PLAN.md and the repository rules.
I will replace only the old shared gate image digest where required and add the requested changelog line.
I will verify the old digest is absent from the permitted task files, confirm release-ci.yml remains unchanged, and run focused checks.
The first changelog insertion expected the wrong heading and stopped after the workflow edits; I found the actual Unreleased heading and added the line there.
Next I will run the focused Node prerequisite tests and inspect the final diff and old digest search.
The image-specific Node test passed; the broader prerequisite suite had one unrelated sandbox-shim failure. The full gate was not run per the session budget. Final diff is limited to the requested workflows, changelog, and this required run note; release-ci.yml is unchanged.
