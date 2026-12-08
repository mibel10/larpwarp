"""Compile and check the opt-in WARP shadow-pass experiment with DXC."""
import argparse
from pathlib import Path
import re
import subprocess
import struct

PASSES = {
    "07c93bfb77fecebb.compute": ("(?:rawBufferStore|bufferStore)", "textureStore"),
    "32ed072b9f845048.compute": ("(?:rawBufferStore|bufferStore)",),
    "5f13c9550dc4ab39.compute": ("bufferStore",),
    "f607780aa8e502d0.compute": ("bufferStore",),
}
ROOT = Path(__file__).resolve().parents[2]


def check(asm, stores):
    if re.search(r"rayquery|traceray|raytracingaccelerationstructure|createHandleForLib",
                 asm, re.I):
        raise ValueError("Unexpected ray-tracing operation or binding in the pilot DXIL")
    for store in stores:
        if not re.search(r"@dx\.op\." + store + r"\.", asm):
            raise ValueError(f"Replacement is missing a required store: {store}")
    if "Root Signature:" in asm:
        raise ValueError("Replacement has its own root signature")


def check_container(data):
    def u32(offset):
        return struct.unpack_from("<I", data, offset)[0]

    if data[:4] != b"DXBC" or u32(24) != len(data):
        raise ValueError("Invalid DXBC header")
    parts = {}
    for i in range(u32(28)):
        offset = u32(32 + i * 4)
        size = u32(offset + 4)
        if offset + 8 + size > len(data):
            raise ValueError("Truncated DXBC part")
        parts[data[offset:offset + 4]] = data[offset + 8:offset + 8 + size]
    flags, = struct.unpack("<Q", parts[b"SFI0"])
    if flags & 0x00100000:
        raise ValueError("Unexpected Raytracing Tier 1.1 feature flag")
    psv = parts[b"PSV0"]
    info, = struct.unpack_from("<I", psv)
    count, = struct.unpack_from("<I", psv, info + 4)
    if count:
        stride, = struct.unpack_from("<I", psv, info + 8)
        if stride < 24:
            raise ValueError("PSV0 lacks typed resource records")
        for i in range(count):
            kind, = struct.unpack_from("<I", psv, info + 12 + i * stride + 16)
            if kind == 16:
                raise ValueError("Unexpected acceleration structure in PSV0")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--dxc", default="dxc")
    p.add_argument("--output", type=Path, required=True,
                   help="path to the normal shader-replace directory")
    args = p.parse_args()
    normal = args.output / "07c93bfb77fecebb.compute.interface"
    if not normal.is_file():
        p.error(f"first use a compiled stock shader-replace directory: {normal}")
    for name, stores in PASSES.items():
        compile_pass(args.dxc, args.output, name, stores)


def compile_pass(dxc, output, name, stores):
    source = ROOT / "shaders" / "replace" / f"{name}.hlsl"
    for slots, sub in [(1_000_000, ""), (2_097_152, "heap-2097152")]:
        out = output / "warp-shadow-miss" / sub
        out.mkdir(parents=True, exist_ok=True)
        target = out / f"{name}.dxil"
        temporary = target.with_suffix(".tmp")
        try:
            subprocess.run([dxc, "-nologo", "-T", "cs_6_6", "-E", "main",
                            "-HV", "2021", "-O3", "-Qstrip_debug", "-Qstrip_reflect",
                            f"-DLARP_VIEW_HEAP_SIZE={slots}u", "-DLARP_WARP_SHADOW_MISS=1",
                            str(source), "-Fo", str(temporary)], check=True)
            asm = subprocess.check_output([dxc, "-dumpbin", str(temporary)], text=True)
            check(asm, stores)
            if name == "5f13c9550dc4ab39.compute":
                writes = re.findall(r"call void @dx\.op\.bufferStore\.f32\([^\n]+", asm)
                if len(writes) != 1 or not re.search(
                    r"(?:float 5\.000000e-01, ){4}i8 15\)", writes[0]
                ):
                    raise ValueError("Near irradiance does not store float4(0.5) with all channels enabled")
            check_container(temporary.read_bytes())
            temporary.replace(target)
            print(f"{slots}: validated {target}")
        finally:
            temporary.unlink(missing_ok=True)


if __name__ == "__main__":
    main()
