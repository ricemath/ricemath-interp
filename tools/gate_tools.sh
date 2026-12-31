# Sourced by tools/gate.sh and by the part files of tools/gate.d/. Defines check_tools only.
# check_tools NAME...: every NAME is a program on PATH, or one of these forms:
#   target:TRIPLE   an installed Rust target
#   perl:MODULE     a Perl module
#   r:PACKAGE       an R package
#   dir:PATH        a folder that must exist
# For each missing item it prints "MISSING TOOL: NAME" on standard error. It returns 1 when any
# item is missing, so that one run names all of them at one time.
check_tools() {
  local item missing=0 installed=""
  for item in "$@"; do
    case "$item" in
      target:*)
        if [ -z "$installed" ]; then installed=$(rustup target list --installed 2>/dev/null || true); fi
        case $'\n'"$installed"$'\n' in
          *$'\n'"${item#target:}"$'\n'*) ;;
          *) printf 'MISSING TOOL: %s\n' "$item" >&2; missing=1 ;;
        esac ;;
      perl:*)
        perl "-M${item#perl:}" -e1 >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$item" >&2; missing=1; } ;;
      r:*)
        Rscript -e "library(${item#r:})" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$item" >&2; missing=1; } ;;
      dir:*)
        [ -d "${item#dir:}" ] || { printf 'MISSING TOOL: %s\n' "$item" >&2; missing=1; } ;;
      *)
        command -v "$item" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$item" >&2; missing=1; } ;;
    esac
  done
  return "$missing"
}
