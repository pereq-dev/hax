#!/usr/bin/env bash
# Selects the FLS tests a backend runs for the changes between a base commit
# and HEAD (or a second commit).
#
#   .utils/fls-changed-tests.sh <backend> <base> [<head>]
#
# Prints one of:
#   all     a file the pipeline of the backend depends on changed, including
#           the tool versions `cargo-hax` or the flake pins; run without
#           --matching
#   none    no test file changed
#   some    followed by one `-m <chapter>/<section>/<name>` line per test whose
#           file was added, modified, or renamed, to be passed to the driver
set -euo pipefail

usage="usage: $0 <backend> <base-commit> [<head-commit>]"
backend="${1:?$usage}"
base="${2:?$usage}"
head="${3:-HEAD}"
range="$base...$head"
tests_dir='tests/fls/src/'

# Paths outside the test files whose change can move the observed stages.
full_run_paths=(
  'cli/'
  'hax-lib/'
  'hax-types/'
  'tests/hax-test-macros/'
  'Cargo.toml'
  'Cargo.lock'
  '.cargo/'
  'rust-toolchain.toml'
  'flake.nix'
  'flake.lock'
  '.github/workflows/fls-tests.yml'
  '.utils/fls-changed-tests.sh'
)
# The proof libraries under `full_run_paths` of the backends, each read by
# its own backend only. The models in `core-models` reach a backend only
# through its proof library.
proof_libs=(
  'hax-lib/core-models/'
  'hax-lib/proof-libs/coq/'
  'hax-lib/proof-libs/fstar/'
  'hax-lib/proof-libs/fstar-secret-integers/'
  'hax-lib/proof-libs/legacy-lean/'
  'hax-lib/proof-libs/lean/'
  'hax-lib/proof-libs/proverif/'
  'hax-lib/proofs/fstar/'
)
case "$backend" in
  lean)
    own_libs=('hax-lib/proof-libs/lean/')
    ;;
  fstar | proverif)
    if [ "$backend" = fstar ]; then
      own_libs=('hax-lib/proof-libs/fstar/' 'hax-lib/proofs/fstar/')
    else
      own_libs=('hax-lib/proof-libs/proverif/')
      # The patch the flake applies to ProVerif.
      full_run_paths+=('examples/proverif-psk/pv_div_by_zero_fix.diff')
    fi
    # The hax frontend and engine, which the Lean pipeline does not run.
    full_run_paths+=('frontend/' 'engine/' 'rust-engine/')
    ;;
  *)
    echo "$usage; unknown backend \`$backend\`" >&2
    exit 2
    ;;
esac
# Paths under `full_run_paths` that the pipeline of the backend never reads.
exempt_paths=()
for lib in "${proof_libs[@]}"; do
  [[ " ${own_libs[*]} " == *" $lib "* ]] || exempt_paths+=("$lib")
done

# Without rename detection, a file moved out of a full-run path is listed
# under its old path too.
changed="$(git diff --name-only --no-renames "$range" --)"
while IFS= read -r file; do
  for path in "${exempt_paths[@]}"; do
    [[ "$file" == "$path"* ]] && continue 2
  done
  for path in "${full_run_paths[@]}"; do
    if [[ "$file" == "$path"* ]]; then
      echo all
      exit 0
    fi
  done
done <<<"$changed"

# A test file `<chapter>/<section>/<name>.rs` selects itself.
selected="$(git diff --name-only --diff-filter=AMR -M "$range" -- "$tests_dir" \
  | sed -nE "s#^${tests_dir}([^/]+/[^/]+/[^/]+)\.rs\$#\1#p" | sort -u || true)"
if [ -z "$selected" ]; then
  echo none
  exit 0
fi
echo some
while IFS= read -r test; do
  echo "-m $test"
done <<<"$selected"
