step "Ada: gnatcheck with ada/gnatcheck.rules"
if command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a finding and writes its findings to gnatcheck.out in the
  # object folder. Remove an old file first, so that an earlier run cannot be shown as this one.
  gnatcheck_out="$ADA_OBJ/gnatcheck.out"
  rm -f "$gnatcheck_out"
  gnatcheck_rc=0
  gnatcheck_text=$(cd ada && gnatcheck -q -P ricemath_interp.gpr -rules -from=gnatcheck.rules 2>&1) || gnatcheck_rc=$?
  if [ "$gnatcheck_rc" -ne 0 ]; then
    findings=""
    if [ -f "$gnatcheck_out" ]; then
      findings=$(grep -E '^[^[:space:]]+\.(ads|adb|ada|gpr):[0-9]+:[0-9]+' "$gnatcheck_out" || true)
    fi
    if [ -n "$findings" ]; then
      printf 'gnatcheck findings (file:line:column, rule text), from %s:\n%s\n' "$gnatcheck_out" "$findings" >&2
    else
      printf 'gnatcheck output:\n%s\n' "$gnatcheck_text" >&2
      printf 'gnatcheck: no finding line with file, line and column in %s\n' "$gnatcheck_out" >&2
    fi
    fail "gnatcheck found rule violations (exit $gnatcheck_rc)"
  fi
else echo "SKIPPED: gnatcheck is not installed"; fi
