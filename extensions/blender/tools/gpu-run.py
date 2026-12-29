#!/usr/bin/env python3
"""Check device observations and export arrays for an X_eTaL scene."""
import hashlib
import importlib.util
import copy
import json
from pathlib import Path
import shutil
import subprocess
import sys

EXT = Path(__file__).resolve().parents[1]
ROOT = EXT.parents[1]
OUT = EXT / "work/gpurun"
DATA = EXT / "demos/gpu-build-data"
spec = importlib.util.spec_from_file_location("gpu_profile", EXT / "tools/gpu-profile.py")
observer = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer)


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def command(args):
    p = subprocess.run(list(map(str, args)), cwd=ROOT, text=True, capture_output=True, check=True)
    return p.stdout, p.stderr


# Apple's OpenCL may run independent kernels side by side in an in-order
# queue (seen on the M1 Ultra). This check keeps the order that data
# needs and lets the two chains (k0 then reduce_add_long, k1 then
# reduce_add_float) overlap; every other check is the observer's own.
CHAINS = (("k0", "reduce_add_long"), ("k1", "reduce_add_float"))
STRICT = observer.validate
APPLE = ("m1max.json", "m1ultra.json", "m1-device.stdout", "m1-device.stderr", "m1-tool-sha.txt")
ULTRA_RUNS = 12


def validate_dependencies(record):
    calm = copy.deepcopy(record)
    for i, e in enumerate(calm["events"]):
        e.update(queued_ns=4*i+1, submitted_ns=4*i+2, start_ns=4*i+3, end_ns=4*i+4)
    STRICT(calm)
    events = {e["name"]: e for e in record["events"]}
    for e in record["events"]:
        q, s, a, b = (e[k] for k in ("queued_ns", "submitted_ns", "start_ns", "end_ns"))
        if not 0 < q <= s <= a < b:
            raise ValueError("invalid profiling timestamps")
    uploads = [e for e in record["events"] if e["kind"] == "upload"]
    kernels = [e for e in record["events"] if e["kind"] == "kernel"]
    downloads = [e for e in record["events"] if e["kind"] == "download"]
    for earlier, later in zip(uploads + downloads, (uploads + downloads)[1:]):
        if later["start_ns"] < earlier["end_ns"]:
            raise ValueError("transfers out of order")
    if min(k["start_ns"] for k in kernels) < uploads[-1]["end_ns"]:
        raise ValueError("a kernel started before its inputs arrived")
    for first, second in CHAINS:
        if events[second]["start_ns"] < events[first]["end_ns"]:
            raise ValueError("a reduction started before its map ended")
    if downloads[0]["start_ns"] < max(k["end_ns"] for k in kernels):
        raise ValueError("a readback started before the kernels ended")


def overlaps(record):
    kernels = [e for e in record["events"] if e["kind"] == "kernel"]
    found = []
    for i, a in enumerate(kernels):
        for b in kernels[i+1:]:
            shared = min(a["end_ns"], b["end_ns"]) - max(a["start_ns"], b["start_ns"])
            if shared > 0:
                found.append({"kernels": [a["name"], b["name"]], "ns": shared})
    return found


def apple_trace(path, name, strict):
    trace = json.loads(path.read_text())
    if trace["observer_sha256"] != sha(EXT / "tools/gpu-profile.py"):
        raise ValueError(name + ": observer changed; collect a fresh trace")
    for artifact, digest in trace["artifacts_sha256"].items():
        if sha(DATA / artifact) != digest:
            raise ValueError(name + ": compiler artifact changed")
    if trace["device"]["name"] != name or trace["device"]["host_unified_memory"] != 1:
        raise ValueError(name + ": review changed device architecture")
    for r in trace["records"]:
        (observer.validate if strict else validate_dependencies)(r)
    return trace


def apple(max_trace):
    """The M1 Max capture made on that machine, checked strictly; an M1
    Ultra capture made here, checked by its data dependencies; the pinned
    runtime's answer on this Mac's GPU."""
    OUT.mkdir(parents=True, exist_ok=True)
    apple_trace(Path(max_trace), "Apple M1 Max", True)
    shutil.copy2(max_trace, OUT / "m1max.json")
    # The overlap comes and goes (in the first trials of a fresh process),
    # so a fixed series is kept whole: twelve runs, each its own process
    # as the observer is run, three trials each, every trial published.
    runs = []
    for i in range(ULTRA_RUNS):
        one = OUT / f"m1ultra-run{i}.json"
        command([sys.executable, Path(__file__), "ultra-one", one])
        runs.append(json.loads(one.read_text()))
        one.unlink()
    result = runs[0]
    if result["device"]["name"] != "Apple M1 Ultra":
        raise ValueError("this capture is for the M1 Ultra")
    result["records"] = [dict(r, run=i, trial=r["trial"]) for i, run in enumerate(runs) for r in run["records"]]
    result["setup_ms_runs"] = [run["setup_ms"] for run in runs]
    result["order_check"] = "data dependencies: uploads, then each map before its sum, then readbacks; the two chains may overlap"
    result["overlaps"] = [overlaps(r) for r in result["records"]]
    (OUT / "m1ultra.json").write_text(json.dumps(result, indent=2) + "\n")
    binary = ROOT / "work/gpu-video-target/release/xetal-gpu"
    stdout, stderr = command([binary, "run", DATA / "pipeline.xir", "--device", "opencl:0",
                              "--schedule", ROOT / "work/gpu/schedules/apple-m1-max.toml", "--time"])
    if stdout.split() != ["32", "16.625"] or "(device)" not in stderr:
        raise ValueError("pinned runtime disagrees on the M1 Ultra")
    (OUT / "m1-device.stdout").write_text(stdout)
    (OUT / "m1-device.stderr").write_text(stderr)
    (OUT / "m1-tool-sha.txt").write_text(sha(binary) + "\n")


def apple_rows(trace, trial=2):
    r = trace["records"][trial]
    kernels = [e for e in r["events"] if e["kind"] == "kernel"]
    origin = kernels[0]["start_ns"]
    return r, [[(e["start_ns"] - origin) / 1000, (e["end_ns"] - origin) / 1000] for e in kernels]


def collect():
    OUT.mkdir(parents=True, exist_ok=True)
    command([ROOT / ".venv/bin/python3", EXT / "tools/gpu-build.py", "verify"])
    command([ROOT / ".venv/bin/python3", EXT / "tools/gpu-profile.py", "--output", OUT / "rtx.json"])
    binary = ROOT / "work/gpu-video-target/release/xetal-gpu"
    for kind, args in (("device", ["--device", "opencl:0", "--schedule", ROOT / "work/gpu/schedules/nvidia-rtx5060-ti.toml", "--time"]),
                       ("cpu", ["--device", "cpu"])):
        stdout, stderr = command([binary, "run", DATA / "pipeline.xir", *args])
        if stdout.split() != ["32", "16.625"]:
            raise ValueError("pinned runtime disagrees with evaluator")
        (OUT / (kind + ".stdout")).write_text(stdout)
        (OUT / (kind + ".stderr")).write_text(stderr)
    (OUT / "tool-sha.txt").write_text(sha(binary) + "\n")


def prepare():
    trace = json.loads((OUT / "rtx.json").read_text())
    if trace["observer_sha256"] != sha(EXT / "tools/gpu-profile.py"):
        raise ValueError("observer changed; collect a fresh trace")
    for name, digest in trace["artifacts_sha256"].items():
        if sha(DATA / name) != digest:
            raise ValueError("compiler artifact changed")
    if "RTX 5060 Ti" not in trace["device"]["name"] or trace["device"]["host_unified_memory"]:
        raise ValueError("review changed device architecture")
    for r in trace["records"]:
        observer.validate(r)
    for k in ("cpu", "device"):
        if (OUT / (k + ".stdout")).read_text().split() != ["32", "16.625"]:
            raise ValueError("missing independent runtime result")
    if "(device)" not in (OUT / "device.stderr").read_text():
        raise ValueError("missing pinned runtime profiling")
    r = trace["records"][2]
    events = r["events"]
    kernels = [e for e in events if e["kind"] == "kernel"]
    origin = kernels[0]["start_ns"]
    span = (kernels[-1]["end_ns"] - origin) / 1000
    timings = [[(e["start_ns"] - origin) / 1000, (e["end_ns"] - origin) / 1000] for e in kernels]
    h = r["host_ms"]
    stats = [trace["device"]["compute_units"], trace["device"]["host_unified_memory"],
             sum(e["bytes"] for e in events if e["kind"] == "upload"),
             sum(e["bytes"] for e in events if e["kind"] == "download"), trace["setup_ms"], h["total"],
             h["bind"], h["upload"], h["launch"], h["download"],
             sum(b-a for a,b in timings), span, *r["outputs"]]
    (OUT / "stats.txt").write_text(" ".join(map(str, stats)) + "\n")
    (OUT / "timings.txt").write_text("\n".join(" ".join(map(str, row)) for row in timings) + "\n")
    (OUT / "timing-labels.txt").write_text("|".join(f'{e["name"]}: {(e["end_ns"]-e["start_ns"])/1000:.3f} us' for e in kernels))
    # Emulate the emitted local-memory tree, including 248 padded zeros.
    state = [max(x + x*w, 0) for x,w in zip(range(1,9), [1,-1]*4)] + [0]*248
    states = [state.copy()]
    for stride in (128,64,32,16,8,4,2,1):
        for i in range(stride):
            state[i] += state[i+stride]
        states.append(state.copy())
    if state[0] != r["outputs"][0]:
        raise ValueError("illustrated reduction disagrees with device")
    (OUT / "reduction.txt").write_text("\n".join(" ".join(map(str,row)) for row in states) + "\n")
    (OUT / "reduction-labels.txt").write_text("|".join(" + ".join(map(str,row[:min(8,active)])) for row,active in zip(states, (256,128,64,32,16,8,4,2,1))) + "|")
    (OUT / "host-labels.txt").write_text("|".join(f"{k}: {h[k]*1000:.3f} us" for k in ("bind","upload","launch","download")))
    # Apple observations made elsewhere (an RTX collection) come from the
    # published evidence.
    for name in APPLE:
        if not (OUT / name).exists():
            shutil.copy2(EXT / "demos/gpu-run-data" / name, OUT / name)
    # Apple M1 Max (captured there) and M1 Ultra (here): trial 2 of each,
    # chosen before capture as for the RTX; each on its own device clock.
    m1max = apple_trace(OUT / "m1max.json", "Apple M1 Max", True)
    m1ultra = apple_trace(OUT / "m1ultra.json", "Apple M1 Ultra", False)
    for k in ("device.stdout", "device.stderr", "tool-sha.txt"):
        if not (OUT / f"m1-{k}").exists():
            raise ValueError("missing the pinned runtime's M1 result")
    rows, labels, apple_stats = [], [], []
    hit = next((i for i, r in enumerate(m1ultra["records"]) if overlaps(r)), 2)
    picks = (("Max", m1max, 2), ("Ultra", m1ultra, 2), ("Ultra", m1ultra, hit))
    for chip, trace, trial in picks:
        r, t = apple_rows(trace, trial)
        rows += t
        kernels = [e for e in r["events"] if e["kind"] == "kernel"]
        labels += [f'{chip} {e["name"]}: {(e["end_ns"]-e["start_ns"])/1000:.3f} us' for e in kernels]
        apple_stats += [trace["device"]["compute_units"], trace["device"]["host_unified_memory"],
                        sum(b-a for a,b in t), max(b for a,b in t), r["host_ms"]["upload"], trace["setup_ms"]]
    overlapped = [bool(overlaps(r)) for r in m1ultra["records"]]
    shown = m1ultra["records"][hit]
    apple_stats += [sum(overlapped), len(overlapped), shown["run"] + 1, shown["trial"],
                    sum(o["ns"] for o in overlaps(shown)) / 1000]
    (OUT / "m1-timings.txt").write_text("\n".join(" ".join(map(str, row)) for row in rows) + "\n")
    (OUT / "m1-labels.txt").write_text("\n".join("|".join(labels[i:i+4]) for i in (0, 4, 8)) + "\n")
    (OUT / "m1-stats.txt").write_text(" ".join(map(str, apple_stats)) + "\n")
    names = ["rtx.json", "device.stdout", "device.stderr", "cpu.stdout", "cpu.stderr", "tool-sha.txt", "stats.txt", "timings.txt", "timing-labels.txt", "reduction.txt", "reduction-labels.txt", "host-labels.txt",
             "m1max.json", "m1ultra.json", "m1-device.stdout", "m1-device.stderr", "m1-tool-sha.txt", "m1-timings.txt", "m1-labels.txt", "m1-stats.txt"]
    manifest = {"schema": 1, "gpu_commit": (ROOT / "GPU_COMMIT").read_text().strip(),
                "selected_trial": 2, "all_trials_retained": True,
                "limits": "RTX 5060 Ti, M1 Max and M1 Ultra observations; each device on its own clock, never compared as a benchmark. The M1 Max trace was captured on that machine and checked strictly; the M1 Ultra trace was checked by data dependencies, its driver running the two independent chains side by side in some trials (recorded as overlaps). Both report unified host memory; the observer still copies with blocking writes, so no zero-copy is claimed. Work-group placement and reduction animation are algorithm diagrams, not hardware traces. Host launch time contains device execution; never add them. Separate host/device clocks. No benchmark or speedup claim.",
                "files_sha256": {n: sha(OUT/n) for n in names},
                "inputs_sha256": {str(p.relative_to(ROOT)): sha(p) for p in [EXT / "tools/gpu-run.py", EXT / "tools/gpu-profile.py", ROOT / "GPU_COMMIT", DATA / "manifest.json"]}}
    (OUT / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    return manifest


def verify(directory=OUT):
    m = json.loads((directory / "manifest.json").read_text())
    for n, digest in m["files_sha256"].items():
        if sha(directory/n) != digest:
            raise ValueError("recorded evidence changed: " + n)
    for n, digest in m["inputs_sha256"].items():
        if sha(ROOT/n) != digest:
            raise ValueError("evidence input changed: " + n)
    trace = json.loads((directory/"rtx.json").read_text())
    for record in trace["records"]:
        observer.validate(record)
    for name, strict in (("m1max.json", True), ("m1ultra.json", False)):
        for record in json.loads((directory/name).read_text())["records"]:
            (observer.validate if strict else validate_dependencies)(record)
    print("PASS GPU execution evidence and event traces")


if __name__ == "__main__":
    action = sys.argv[1] if len(sys.argv) > 1 else "prepare"
    if action == "collect":
        collect()
        prepare()
    elif action == "apple":
        apple(sys.argv[2] if len(sys.argv) > 2 and sys.argv[2] else Path.home() / "m1max.json")
        prepare()
    elif action == "ultra-one":
        observer.validate = validate_dependencies
        Path(sys.argv[2]).write_text(json.dumps(observer.profile(DATA, 0)))
    elif action == "prepare":
        prepare()
    elif action == "verify":
        verify()
    elif action == "publish":
        verify()
        dest = EXT / "demos/gpu-run-data"
        dest.mkdir(parents=True, exist_ok=True)
        m = json.loads((OUT/"manifest.json").read_text())
        for name in [*m["files_sha256"], "manifest.json"]:
            shutil.copy2(OUT/name, dest/name)
    else:
        raise ValueError("unknown action")
