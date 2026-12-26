#!/bin/bash
# Rebuilds, in a patched copy of the Rattle repository, only the crates that the patch reaches.
# build.sh UPSTREAM/rattle PATCHED/rattle
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); up=$(realpath "$1"); cd "$2"
python3 "$here/patch.py" .
source bootstrap/steps.sh
rc=$PWD/build/rattle; s=build/w
export JOBS=$(nproc)
if [ ! -d $s ]; then mkdir -p $s; cp $up/build/stage5/*.{bodies,interface,codegen-interface,object} $s/; fi
mapfile -t all < <(crates compiler/cli/rattle)
declare -A dirty deps
for c in "${all[@]}"; do deps[$c]=$(dependencies "$c" | tr '\n' ' '); done
list=()
for c in "${all[@]}"; do
  d=; [ "$(name "$c")" = wasm_hooks ] && d=1
  for x in ${deps[$c]}; do [ "${dirty[$x]:-}" ] && d=1; done
  if [ "$d" ]; then dirty[$c]=1; list+=("$c"); fi
done
echo "${#list[@]} of ${#all[@]} crates: $(for c in "${list[@]}"; do name $c; done | tr '\n' ' ')"
for c in "${list[@]}"; do
  source_step $rc $s "$c" bodies & a=$!; source_step $rc $s "$c" interface & b=$!
  source_step $rc $s "$c" codegen-interface; wait $a; wait $b
done
echo "bodies done $SECONDS s"
pids=(); for c in "${list[@]}"; do optimize_crate $rc $s "$c" & pids+=($!); done
for p in "${pids[@]}"; do wait $p; done
echo "objects done $SECONDS s"
link $rc $s rattle --image $image
mv $s/rattle build/rattle-wasm; rm -f $s/rattle.link
echo "linked $SECONDS s"
