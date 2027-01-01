echo "== parts list and pkg-config file of the C library"
set -e
work=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-interp-capi "$work/capi.cdx.json"
python3 -I -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$work/capi.cdx.json"
mkdir -p "$work/pkg/include" "$work/pkg/lib"
cp capi/include/ricemath_interp.h "$work/pkg/include/"
cp target/release/libricemath_interp_capi.so "$work/pkg/lib/"
python3 -I tools/c_pkg_config.py "$work/pkg" ricemath_interp_capi
flags=$(PKG_CONFIG_PATH="$work/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_interp_capi)
# shellcheck disable=SC2086
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $flags -o "$work/example"
LD_LIBRARY_PATH="$work/pkg/lib" "$work/example" > /dev/null
