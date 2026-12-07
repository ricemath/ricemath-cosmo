# COSMO-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB worker notes
Plan: make wasm/js publishable as @ricemath/cosmo (package.json files/publishConfig/engines),
add load() with no argument that reads the packaged cosmo.wasm, add wasm/build-npm.sh, README,
.github/workflows/npm.yml (OIDC trusted publishing, pinned actions), and wasm/tests/package.mjs
that packs, installs and imports the tarball. Nothing is published.
