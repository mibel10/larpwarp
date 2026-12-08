"""Compile and check the opt-in WARP shadow-pass experiment with DXC."""
import argparse
from pathlib import Path
import re
import subprocess

NAME = "07c93bfb77fecebb.compute"
ROOT = Path(__file__).resolve().parents[2]


def check(asm):
    if re.search(r"rayquery|traceray|raytracingaccelerationstructure|createHandleForLib",
                 asm, re.I):
        raise ValueError("Unexpected ray-tracing operation or binding in the pilot DXIL")
    if not re.search(r"@dx\.op\.(rawBufferStore|bufferStore)", asm):
        raise ValueError("Pilot no longer writes the original packed buffer")
    if not re.search(r"@dx\.op\.textureStore", asm):
        raise ValueError("Pilot no longer writes the original texture")
    if "Root Signature:" in asm:
        raise ValueError("Replacement has its own root signature")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--dxc", default="dxc")
    p.add_argument("--output", type=Path, required=True,
                   help="path to the normal shader-replace directory")
    args = p.parse_args()
    source = ROOT / "shaders" / "replace" / f"{NAME}.hlsl"
    normal = args.output / f"{NAME}.interface"
    if not normal.is_file():
        p.error(f"first use a compiled stock shader-replace directory: {normal}")
    for slots, sub in [(1_000_000, ""), (2_097_152, "heap-2097152")]:
        out = args.output / "warp-shadow-miss" / sub
        out.mkdir(parents=True, exist_ok=True)
        target = out / f"{NAME}.dxil"
        temporary = target.with_suffix(".tmp")
        try:
            subprocess.run([args.dxc, "-nologo", "-T", "cs_6_6", "-E", "main",
                            "-HV", "2021", "-O3", "-Qstrip_debug", "-Qstrip_reflect",
                            f"-DLARP_VIEW_HEAP_SIZE={slots}u", "-DLARP_WARP_SHADOW_MISS=1",
                            str(source), "-Fo", str(temporary)], check=True)
            asm = subprocess.check_output([args.dxc, "-dumpbin", str(temporary)], text=True)
            check(asm)
            temporary.replace(target)
            print(f"{slots}: validated {target}")
        finally:
            temporary.unlink(missing_ok=True)


if __name__ == "__main__":
    main()
