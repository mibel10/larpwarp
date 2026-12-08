"""Audit the mixed shadow pass without installing any generated shader."""
import argparse
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "shaders/replace/0873f80dd84a3c5c.compute.hlsl"


def compile_dump(dxc, source, output, slots):
    subprocess.run(
        [dxc, "-T", "cs_6_6", "-E", "main", "-HV", "2021", "-O3",
         "-Qstrip_debug", "-Qstrip_reflect", f"-DLARP_VIEW_HEAP_SIZE={slots}u",
         "-I", str(SOURCE.parent), str(source), "-Fo", str(output)],
        check=True,
    )
    return subprocess.check_output([dxc, "-dumpbin", str(output)], text=True)


def count(asm, names):
    return len(re.findall(r"\bcall\s+[^@\n]+@dx\.op\.(?:" + names + r")[.(]", asm))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dxc", default="dxc")
    args = parser.parse_args()

    # First specialize only the predicates, then remove the three query blocks.
    # Keep the input and output addressing code in both versions.
    forced_miss, replaced = re.subn(
        r"(?m)^(\s*_(?:1359|1234|1247)) = _\d+ == 1u;$",
        r"\1 = false;",
        SOURCE.read_text(),
    )
    if replaced != 3:
        raise ValueError(f"Expected three hit predicates, got {replaced}")

    no_queries, removed = re.subn(
        r"(?m)^([ ]*)RayDesc [^\n]+\n[\s\S]*?^[ ]*(_(?:1359|1234|1247)) = false;",
        r"\1\2 = false;",
        forced_miss,
    )
    no_queries, declared = re.subn(
        r"(?m)^(?:uniform RaytracingAccelerationStructure|static RayQuery<)[^\n]+\n",
        "",
        no_queries,
    )
    if removed != 3 or declared != 5:
        raise ValueError(f"Expected three query blocks and five declarations, got {removed}, {declared}")

    with tempfile.TemporaryDirectory(prefix="larp-mixed-shadow-audit-") as directory:
        tmp = Path(directory)
        miss_file = tmp / "forced-miss.hlsl"
        miss_file.write_text(forced_miss)
        no_query_file = tmp / "no-queries.hlsl"
        no_query_file.write_text(no_queries)
        for slots in (1_000_000, 2_097_152):
            for label, source, expected_stores, expected_queries in (
                ("stock", SOURCE, 2, 3),
                ("forced-miss", miss_file, 0, 3),
                ("no-queries", no_query_file, 0, 0),
            ):
                asm = compile_dump(args.dxc, source, tmp / "audit.dxil", slots)
                stores = count(asm, r"(?:rawBuffer|buffer|texture)Store\w*")
                traces = count(asm, r"rayQuery_TraceRayInline\w*")
                counters = count(asm, r"atomic\w*|bufferUpdateCounter")
                float_stores = re.findall(r"call void @dx\.op\.bufferStore\.f32\([^\n]+", asm)
                flag_sets = len(re.findall(r"\bor i32 [^\n]+, 32768\b", asm))
                if (stores, traces, counters, flag_sets) != (expected_stores, expected_queries, 0, expected_stores):
                    raise ValueError(f"{slots} {label}: unexpected operations {(stores, traces, counters, flag_sets)}")
                if len(float_stores) != expected_stores or any("i8 15)" not in line for line in float_stores):
                    raise ValueError(f"{slots} {label}: typed float4 output changed")
                print(f"{slots} {label} traces={traces} stores={stores} atomics_or_counters={counters}")


if __name__ == "__main__":
    main()
