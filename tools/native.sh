# native.sh NAME ROOT ARGS.. : builds with the untouched compiler, runs, saves the output (and memory with `dump`)
. "$(dirname "$0")/env.sh"; H=$(cd "$(dirname "$0")/.." && pwd); mkdir -p /tmp/nat /tmp/rb; cd "$H"
$UP/build/rattle build --unproved -O3 --crate-name $1 --output /tmp/nat/$1 --library-crates $LC $RTI $1=$2,core,alloc,std 2>&1 | grep -v "^note\|no theorem" 
/tmp/nat/$1 "${@:3}" > "$H/out/$1.txt"; [ "$3" = dump ] && cp /tmp/rb/world.bin "$H/out/world.bin"; head -c 300 "$H/out/$1.txt" | head -3
