# rb.sh NAME ROOT : builds natively at O3 and writes the IR dump
. "$(dirname "$0")/env.sh"; H=$(cd "$(dirname "$0")/.." && pwd); mkdir -p /tmp/rb "$H/out"
cd "$H"; t0=$(date +%s%N)
$RW build --unproved -O3 --crate-name $1 --output /tmp/rb/$1 --library-crates $LC $RTI $1=$2,core,alloc,std > /tmp/rb/$1.ir 2> /tmp/rb/$1.err; rc=$?
grep -v "no theorem covers" /tmp/rb/$1.err | head -${3:-60}
echo "rc $rc $((($(date +%s%N)-t0)/1000000)) ms; ir $(wc -c < /tmp/rb/$1.ir) bytes"
[ $rc = 0 ] && cp /tmp/rb/$1.ir "$H/out/$1.ir"; exit $rc
