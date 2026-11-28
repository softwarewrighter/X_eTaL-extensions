#!/usr/bin/env bash
# The planner (CellPlan.xtl): extensions/cell/nets/NAME.net, a netlist,
# planned into extensions/cell/programs/NAME.cell, a command program the
# simulator runs, the preview plays and the live page offers; or into
# programs/OUT.cell (beside a hand-built NAME.cell, to compare).
#   scripts/cell-plan.sh NAME [OUT]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="$root/.venv/bin:$PATH" VIRTUAL_ENV="$root/.venv"
"$root/scripts/venv.sh" --check
name="${1:?usage: cell-plan.sh NAME [OUT]}"
out="${2:-$name}"
cell="$root/extensions/cell"
net="$cell/nets/$name.net"
[ -f "$net" ] || { echo "cell-plan: no netlist $net" >&2; exit 1; }
# built for release: every candidate is a simulation (motion, collisions,
# heat), several times faster optimized
(cd "$root" && cargo build -q --release --workspace)
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
# the netlist as X_eTaL text: backslashes, quotes and newlines escaped
text="$(python3 -c 'import sys; print(open(sys.argv[1]).read().replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n"), end="")' "$net")"
# a netlist of nets (net lines) is planned by search, each step tried on
# the simulator (cp:b_uild); one of neighbor lines by cp:p_lan
plan=p_lan
grep -q '^net ' "$net" && plan=b_uild
cat > "$work/plan.xtl" <<XTL
"cp:" u_se< "CellPlan"
cp:$plan "$text"
XTL
(cd "$cell" && XETAL_PATH="$cell/lib" "$root/target/release/xetal-x" --ext . run "$work/plan.xtl" > "$work/out")
cp "$work/out" "$cell/programs/$out.cell"
echo "cell-plan: $name planned into extensions/cell/programs/$out.cell ($(grep -vc '^#' "$cell/programs/$out.cell") commands)"
