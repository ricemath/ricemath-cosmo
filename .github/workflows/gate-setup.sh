#!/usr/bin/env bash
# Installs the tools that tools/gate.sh needs on a CI runner. Downloads stay here, never in the gate.
set -euo pipefail

# The dated archive fixes the versions of Ubuntu packages and their dependencies.
# Use only this source for the install. Other runner package sources can change.
sudo tee /etc/apt/sources.list.d/ubuntu.sources >/dev/null <<'APT_SOURCES'
Types: deb
URIs: https://snapshot.ubuntu.com/ubuntu/20261201T000000Z/
Suites: noble noble-updates noble-security
Components: main restricted universe multiverse
Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg
Check-Valid-Until: no
APT_SOURCES
sudo tee /etc/apt/preferences.d/gate-snapshot >/dev/null <<'APT_PREFERENCES'
Package: *
Pin: origin snapshot.ubuntu.com
Pin-Priority: 1001
APT_PREFERENCES
APT_OPTIONS=(-o Dir::Etc::sourcelist=/etc/apt/sources.list.d/ubuntu.sources -o Dir::Etc::sourceparts=-)
sudo apt-get "${APT_OPTIONS[@]}" update
sudo apt-get "${APT_OPTIONS[@]}" install -y --allow-downgrades build-essential clang-tidy cppcheck gcc-aarch64-linux-gnu gcc-riscv64-linux-gnu gcc-mingw-w64-x86-64 \
<<<<<<< HEAD
  libc6-dev-arm64-cross libc6-dev-riscv64-cross libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl octave \
  gnucobol3 perltidy python3-dev python3-pip python3-venv qemu-user r-base r-cran-testthat wine wine64
=======
  libc6-dev-arm64-cross libc6-dev-riscv64-cross fortran-fpm gfortran libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl octave \
  perltidy python3-dev python3-pip python3-venv qemu-user r-base r-cran-testthat wine wine64
>>>>>>> origin/dev-002

# The package test restores this location. It must resolve to an existing folder.
octave --no-history --no-gui --no-window-system --norc --quiet \
  --eval "mkdir(fileparts(pkg('local_list')));"

rustup target add --toolchain 1.100.1 aarch64-unknown-linux-gnu riscv64gc-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  @types/node@22.20.7 eslint@9.39.5 prettier@3.10.1 typescript@5.9.3 typescript-eslint@8.74.0

python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.2.0
# Version used by the MATLAB lint checks.
python3 -m pip install --user --break-system-packages miss_hit==0.9.44

go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0

cargo fetch --locked
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
