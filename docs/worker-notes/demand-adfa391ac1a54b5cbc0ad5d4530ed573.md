# Worker notes COSMO-NPM-PUBLISH-JOB-SAFE
- Plan: make npm.yml tag-only publish with environment npm; dry-run on manual run.
- Add tools/check_npm_workflow.py (stdlib, --self-test) and call it from tools/gate.sh.
- Run actionlint and tools/gate.sh; finish with GATE GREEN.
- 22:07 checker self-test and real file pass; running gate
