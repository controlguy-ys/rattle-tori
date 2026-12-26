# all.sh CH.. : plays these chapters side by side and prints one line for each
cd "$(dirname "$0")/.."; for c in "$@"; do (timeout 58 node tools/bot.mjs $c > out/bot$c.txt 2>&1; echo "ch$c: $(tail -n 2 out/bot$c.txt | tr '\n' ' ' | cut -c1-260)") & done; wait
