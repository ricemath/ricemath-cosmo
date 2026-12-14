#!/usr/bin/env bash
set -euo pipefail
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
ROOT=$PWD
perl_work=$(mktemp -d)
mkdir "$perl_work/src" "$perl_work/unpacked"
cp -R perl/. "$perl_work/src/"
(cd "$perl_work/src" && perl Makefile.PL && make distcheck && make dist && make distmeta)
tar -xzf "$perl_work/src/Math-RiceMath-Cosmo-v0.1.1.tar.gz" -C "$perl_work/unpacked"
(cd "$perl_work/unpacked/Math-RiceMath-Cosmo-v0.1.1" && perl Makefile.PL && RICEMATH_COSMO_LIB="$ROOT/target/release/libricemath_cosmo_capi.so" make test) 2>&1 | tail -30
grep -c '"meta-spec"' "$perl_work/src/META.json" || true
echo "WORK $perl_work"
