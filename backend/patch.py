# Patches a copy of the Rattle compiler so that O3 also prints its machine independent IR.
import pathlib, shutil, sys
root = pathlib.Path(sys.argv[1]); here = pathlib.Path(__file__).parent
b = root / "compiler/backend"
shutil.copytree(here / "wasm_hooks", b / "wasm_hooks", dirs_exist_ok=True)
def sub(path, old, new):
    p = b / path; t = p.read_text()
    if new in t: return
    assert t.count(old) == 1, (path, t.count(old))
    p.write_text(t.replace(old, new))
dep = '        "//compiler/backend/hooks",\n'
wdep = dep + '        "//compiler/backend/wasm_hooks",\n'
sub("codegen/optimizing/passes/BUILD.bazel", dep, wdep)
sub("codegen/BUILD.bazel", '        "//compiler/backend/x86/assembler",\n', '        "//compiler/backend/wasm_hooks",\n        "//compiler/backend/x86/assembler",\n')
sub("codegen/optimizing/BUILD.bazel", '        "//compiler/base",\n', '        "//compiler/backend/wasm_hooks",\n        "//compiler/base",\n')
sub("codegen/optimizing/src/lib.rt", "    o3_pipeline::note_plan(tables, refused_plan);\n", "    wasm_hooks::lowered(&id, &graph);\n    o3_pipeline::note_plan(tables, refused_plan);\n")
sub("codegen/optimizing/passes/src/middle.rt", "    middle.simplify.seek_tables(true);\n    simplify_function(function, options, middle, equations, set);\n",
    "    middle.simplify.seek_tables(false);\n    simplify_function(function, options, middle, equations, set);\n    wasm_hooks::simplified(function);\n")
sub("codegen/optimizing/passes/src/options.rt", "            vectorizes: true,\n            doubles: true,\n", "            vectorizes: false,\n            doubles: false,\n")
sub("codegen/src/linked.rt", "    let declared = entry_point(origins.as_slice(), main)?;\n    let sides", "    let declared = entry_point(origins.as_slice(), main)?;\n    wasm_hooks::defined(joined.as_slice());\n    let sides")
