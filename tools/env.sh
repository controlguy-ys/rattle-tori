UP=~/rattle/rattle; RW=~/rattle-wasm/rattle/build/rattle-wasm; L=$UP/bazel-bin/library
LIBS="core os access heap global alloc std"
LC=core,os,access,heap,global,alloc,std
RTI=""; for c in $LIBS; do RTI="$RTI $c=$L/$c/$c.rti"; done
