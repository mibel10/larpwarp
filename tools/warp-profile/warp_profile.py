"""Inventory source-level RT dependencies and summarize slow-command logs."""
import argparse
from collections import defaultdict
import json
from pathlib import Path
import re

ENTRY = re.compile(r"([0-9a-f]{16})\.(compute|pixel|mesh|vertex)\.hlsl")
RT = re.compile(r"\b(RayQuery|TraceRayInline|TraceRay|RaytracingAccelerationStructure)\b")
INCLUDE = re.compile(r'^\s*#\s*include\s*["<]([^">]+)[">]', re.M)
COMMENTS = re.compile(r'/\*.*?\*/|//[^\r\n]*', re.S)
SLOW = re.compile(r"slow list command, ([0-9]+(?:\.[0-9]+)?) ms:\s*(.*)$")
HASH = re.compile(r" \| ([0-9a-f]{16}):")
EARLY = re.compile(r"\bshaders=\[([0-9a-f,]+)\]")
ESCAPE = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")


def inventory(root):
    """Includes conditional code; this is not the compiler's active shader set."""
    root = root.resolve()
    if not root.is_dir():
        raise ValueError(f"shader directory missing: {root}")
    sources = {}

    def read(path):
        if path not in sources:
            body = COMMENTS.sub("", path.read_text(encoding="utf-8-sig"))
            sources[path] = (bool(RT.search(body)), INCLUDE.findall(body))
        return sources[path]

    entries = []
    missing = set()
    for path in sorted(root.glob("*.hlsl")):
        match = ENTRY.fullmatch(path.name)
        if not match:
            continue
        seen = set()
        pending = [path]
        rt_sources = []
        while pending:
            source = pending.pop().resolve()
            if source in seen:
                continue
            seen.add(source)
            if not source.is_relative_to(root) or not source.is_file():
                missing.add(source.name)
                continue
            uses_rt, includes = read(source)
            if uses_rt:
                rt_sources.append(source.relative_to(root).as_posix())
            pending.extend(source.parent / name for name in includes)
        entries.append({"hash": match[1], "stage": match[2],
                        "rt_sources": sorted(rt_sources),
                        "views_file": path.with_suffix(".views").is_file()})
    return {"entries": entries, "missing_includes": sorted(missing)}


def report(lines, limit):
    """Top logged commands, not a complete profile or an FPS measurement."""
    samples = defaultdict(lambda: [0, 0.0, 0.0])
    unmatched = 0
    for line in lines:
        match = SLOW.search(ESCAPE.sub("", line))
        if not match:
            continue
        early = EARLY.search(match[2])
        tokens = early[1].split(",") if early else HASH.findall(match[2])
        hashes = tuple(dict.fromkeys(h for h in tokens if len(h) == 16))
        if not hashes:
            unmatched += 1
            continue
        kind = match[2].split(maxsplit=1)[0]
        ms = float(match[1])
        data = samples[kind, hashes]
        data[0] += 1
        data[1] += ms
        data[2] = max(data[2], ms)
    ranked = sorted(samples.items(), key=lambda row: (-row[1][1], row[0]))
    return {"unattributed_samples": unmatched, "shader_groups": len(ranked),
            "top": [{"command": k, "hashes": h, "samples": vals[0],
                     "logged_ms": round(vals[1], 3), "peak_ms": vals[2]}
                    for (k, h), vals in ranked[:limit]]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--shaders", type=Path)
    parser.add_argument("--log", type=Path)
    parser.add_argument("--top", type=int, default=20)
    args = parser.parse_args()
    if not (args.shaders or args.log) or args.top < 1:
        parser.error("provide --shaders and/or --log, and a positive --top")
    results = {}
    try:
        if args.shaders:
            results["source_inventory"] = inventory(args.shaders)
        if args.log:
            with args.log.open(encoding="utf-8-sig", errors="replace") as log:
                results["slow_command_samples"] = report(log, args.top)
    except (OSError, ValueError) as exc:
        parser.exit(2, f"warp-profile: {exc}\n")
    print(json.dumps(results, indent=2))
    if args.log and not results["slow_command_samples"]["top"]:
        parser.exit(2, "warp-profile: log has no attributable slow commands\n")


if __name__ == "__main__":
    main()
