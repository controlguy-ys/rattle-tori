#!/bin/bash
# pocket.sh : the same game with smaller tables, for the graphics cards and the memory of phones
cd "$(dirname "$0")/.."; S=out/pocket_src; rm -rf $S; mkdir -p $S; cp -r src/* $S/
small() { grep -q "$2" $S/$1 || { echo "pocket: '$2' is not in $1"; exit 1; }; sed -i "s|$2|$3|" $S/$1; }
small rt.rs 'MOST: usize = 2048 \* 1024' 'MOST: usize = 768 * 1024'
small mesh.rs 'MAX_VERTS: usize = 620_000' 'MAX_VERTS: usize = 310_000'
small mesh.rs 'MAX_INDICES: usize = 3_000_000' 'MAX_INDICES: usize = 1_400_000'
small bvh.rs 'MAX_TRIS3: usize = MAX_INDICES / 3 + 60_000' 'MAX_TRIS3: usize = MAX_INDICES / 3 + 160_000'
small bvh.rs 'MAX_NODES3: usize = 900_000' 'MAX_NODES3: usize = 200_000'
small shade.rs 'SHADOW: usize = 3072' 'SHADOW: usize = 2048'
small shade.rs 'SHADOW_CELL: f32 = 0.20' 'SHADOW_CELL: f32 = 0.30'
small raster.rs 'MAX_W: usize = 1600' 'MAX_W: usize = 1120'
small raster.rs 'MAX_H: usize = 900' 'MAX_H: usize = 560'
small raster.rs 'MAX_TRIS: usize = 260_000' 'MAX_TRIS: usize = 110_000'
bash run.sh rb.sh pocket $S/main.rs 60 2>&1 | grep -v '^note'; [ ${PIPESTATUS[0]} = 0 ] || exit 1
node backend/ir2wasm.mjs out/pocket.ir out/pocket.wasm --lean | head -1 & node backend/ir2wgsl.mjs out/pocket.ir out/pocket.json | cut -c1-90; wait
