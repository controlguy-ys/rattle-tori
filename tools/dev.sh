# dev.sh NAME ROOT ARGS.. : the same with the quick code generator
. "$(dirname "$0")/env.sh"; H=$(cd "$(dirname "$0")/.." && pwd); mkdir -p /tmp/dev /tmp/rb; cd "$H"
$UP/build/rattle build --unproved --crate-name $1 --output /tmp/dev/$1 --library-crates $LC $RTI $1=$2,core,alloc,std 2>&1 | grep -v "^note\|no theorem" 
/tmp/dev/$1 "${@:3}" > "$H/out/$1.txt"; [ "$3" = dump ] && cp /tmp/rb/world.bin "$H/out/world.bin"; head -c 300 "$H/out/$1.txt" | head -3
