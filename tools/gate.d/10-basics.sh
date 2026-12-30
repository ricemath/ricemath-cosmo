step "basics: files, versions, workflows, links, words, package (self-test first)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file of the C archive"
pkg_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-cosmo-capi "$pkg_tmp/capi.cdx.json"
test -s "$pkg_tmp/capi.cdx.json"
mkdir -p "$pkg_tmp/pkg/include" "$pkg_tmp/pkg/lib"
cp capi/include/*.h "$pkg_tmp/pkg/include/"
cp target/release/libricemath_cosmo_capi.so "$pkg_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$pkg_tmp/pkg" ricemath_cosmo_capi
PKG_CONFIG_PATH="$pkg_tmp/pkg/lib/pkgconfig" pkg-config --exists ricemath_cosmo_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c \
    $(PKG_CONFIG_PATH="$pkg_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_cosmo_capi) \
    -o "$pkg_tmp/example"
LD_LIBRARY_PATH="$pkg_tmp/pkg/lib" "$pkg_tmp/example" > /dev/null
