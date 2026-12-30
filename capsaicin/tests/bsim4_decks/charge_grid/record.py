#!/usr/bin/env python3
"""Record the intrinsic catalogue grid with the repository's pinned oracle."""
import argparse
from concurrent.futures import ThreadPoolExecutor, as_completed
from itertools import islice, product
import math
import os
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
TEMPERATURES = (-40, 27, 125)
TERMINALS = "dgsb"
BIAS = ["vds", "vgs", "vbs"]
CHARGES = ["q" + i for i in TERMINALS]
PRINTED = ["c" + i + j for i in TERMINALS for j in "dgb"]
READING = re.compile(r"^((?:@|v\()[^\s=]+)\s*=\s*(\S+)\s*$")


def catalogue():
    for line in (HERE / "catalogue.txt").read_text().splitlines():
        if line and not line.startswith("#"):
            device, w, l, supply, *corners = line.split()
            yield device, w, l, float(supply), corners


def biases(supply):
    # BiasGrid::defaults rounds each axis to nanovolts.
    for b, d, g in product(range(3), range(5), range(13)):
        yield (round(d * supply / 4, 9), round(g * supply / 12, 9),
               round(-b * supply / 2, 9))


def deck(device, w, l, corner, temp, points):
    """Reuse the DC deck's MOSFET observation path and discrete corner files."""
    pdk, short = device.split("_", 1)
    nominal = "tt" if pdk == "sky130" else "typical"
    suffix = "" if corner == nominal else "_" + corner
    dc = (HERE.parent / f"pinned_{device}_grid{suffix}.sp").read_text().splitlines()
    library = "\n".join(line for line in dc if line.startswith((".include ", ".lib ")))
    library = os.path.expandvars(library)
    if "$" in library:
        raise ValueError(f"{device}: set its corpus PDK environment variable")
    observe = next(line for line in dc if line.startswith("* observe:"))
    path = re.match(r"\* observe: @m\.x1\.(\S+?)\[vth\]", observe)[1]
    cell = "sky130_fd_pr__" + short if pdk == "sky130" else short
    unit = "" if pdk == "sky130" else "u"
    sign = 1 if "nfet" in short else -1
    instances, print_lines, keys = [], [], []
    ports = {}
    for n, (vd, vg, vb) in enumerate(points):
        # Resolve the sharp C-V transition near zero. At several volts of
        # reverse bias, a larger step resolves attofarads in picocoulombs.
        step = max(1e-6, abs(vb) * 1e-5)
        for suffix, offset in [("l", -step), ("m", 0), ("h", step)]:
            node = f"{n}{suffix}"
            instances.append(f"x{node} d{node} g{node} 0 b{node} {cell} w={w}{unit} l={l}{unit}")
            readings = []
            for terminal, v in zip("dgb", [vd, vg, vb + sign * offset]):
                pin = f"{terminal}{node}"
                instances.append(f"v{pin} {pin} 0 {v:.12g}")
                readings.append(f"v({pin})")
                ports[f"v({pin})"] = v
            names = BIAS + CHARGES + (PRINTED if suffix == "m" else [])
            row = [f"@m.x{node}.{path}[{key}]" for key in names]
            print_lines.append("print " + " ".join(readings + row))
            keys.extend(row)
    # The cold 16 V pair uses ngspice's default gmin stepping. The
    # behavioral drift network of the 20 V nFET uses a finer source ramp.
    steps = 200 if device.startswith("sky130_nfet_20v0") else 100
    solver = ("reltol=1e-8" if "g5v0d16v0" in device else
              f"reltol=1e-9 itl1=500 srcsteps={steps} gminsteps=0")
    return ((HERE / "intrinsic.sp.in").read_text().format(
        device=device, corner=corner, temp=temp, library=library,
        solver=solver,
        instances="\n".join(instances), observations="\n".join(print_lines)), keys, ports)


def measure(binary, text, keys, ports, directory):
    path = directory / "intrinsic.sp"
    path.write_text(text)
    run = subprocess.run([binary, "-n", "-b", path], cwd=directory, text=True,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=True)
    if not re.search(r"^No\. of Data Rows\s*:\s*1\s*$", run.stdout, re.MULTILINE):
        failed = [line for line in run.stdout.splitlines() if
                  "failed" in line.lower() or "aborted" in line.lower() or "singular" in line.lower()]
        raise RuntimeError("operating point failed: " + " | ".join(failed[-6:]))
    readings = {}
    for line in run.stdout.splitlines():
        if match := READING.fullmatch(line):
            name, number = match.groups()
            value = float(number)
            if name in readings or not math.isfinite(value):
                raise ValueError(f"{name}: duplicate or nonfinite reading")
            readings[name] = value
    wanted = set(keys) | ports.keys()
    if readings.keys() != wanted or len(readings) != len(keys) + len(ports):
        missing = sorted(wanted - readings.keys())
        raise RuntimeError(f"missing {missing[:2]} or unexpected reading\n{run.stdout[-2400:]}")
    # Bind the tuple key and both perturbations to measured port voltages.
    for pin, requested in ports.items():
        if abs(readings[pin] - requested) > 1e-9:
            raise ValueError(f"{pin}: measured {readings[pin]}, requested {requested}")
    return iter(readings[k] for k in keys)


def operating(sample):
    """The observation frame of ngspice's charges: the lower-potential
    terminal in its equivalent n-channel model is the operating source."""
    d, g, b, *charges = sample
    return [abs(d), g - min(d, 0.0), b - min(d, 0.0), *charges]


def batches(device, points):
    # Solve a gate sweep at a time through the high-voltage drift networks.
    # Independent copies at the other geometries fit into one operating point.
    size = 13 if "20v0" in device or "16v0" in device else len(points)
    return [points[start:start + size] for start in range(0, len(points), size)]


def record(binary, entry, corner):
    device, w, l, supply, _ = entry
    points = list(biases(supply))
    header = ["temp", "vd", "vg", "vb", *BIAS, *CHARGES, *PRINTED,
              "delta_vd_op", "delta_vg_op", "delta_vb_op", *["delta_" + q for q in CHARGES]]
    rows = [f"# ngspice-47 {device} {corner} W={w}um L={l}um", "\t".join(header)]
    with tempfile.TemporaryDirectory() as tmp:
        for temp in TEMPERATURES:
            for batch in batches(device, points):
                text, keys, ports = deck(device, w, l, corner, temp, batch)
                try:
                    values = measure(binary, text, keys, ports, Path(tmp))
                except (RuntimeError, ValueError, subprocess.SubprocessError) as e:
                    raise RuntimeError(f"{device} {corner} {temp} {batch[0]}..{batch[-1]}: {e}") from e
                for point in batch:
                    low = list(islice(values, 7))
                    middle = list(islice(values, 7 + len(PRINTED)))
                    high = list(islice(values, 7))
                    delta = [h - l for h, l in zip(operating(high), operating(low))]
                    rows.append("\t".join(f"{v:.14g}" for v in (temp, *point, *middle, *delta)))
    target = HERE / f"{device}_{corner}.tsv"
    with tempfile.TemporaryDirectory(dir=HERE) as stage:
        candidate = Path(stage) / target.name
        candidate.write_text("\n".join(rows) + "\n")
        candidate.replace(target)
    print(target.name, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("devices", nargs="*", help="catalogue names (default: all)")
    parser.add_argument("--jobs", type=int, default=1)
    parser.add_argument("--deck", nargs=4, metavar=("DEVICE", "CORNER", "TEMP", "POINT"),
                        help="print the exact measurement deck containing point 1..195")
    args = parser.parse_args()
    entries = list(catalogue())
    if args.deck:
        device, corner, temp, point = args.deck
        entry = next((e for e in entries if e[0] == device), None)
        if (entry is None or corner not in entry[-1] or temp not in ("-40", "27", "125")
                or not point.isdigit() or not 1 <= int(point) <= 195):
            parser.error("choose a catalogue device, its corner, a grid temperature and point 1..195")
        points = list(biases(entry[3]))
        selected = next(batch for batch in batches(device, points) if points[int(point) - 1] in batch)
        text, _, _ = deck(device, entry[1], entry[2], corner, int(temp), selected)
        print(text, end="")
        return
    unknown = set(args.devices) - {e[0] for e in entries}
    if unknown:
        parser.error(f"unknown devices: {sorted(unknown)}")
    binary = subprocess.check_output([HERE.parents[3] / "tools/oracle/ngspice", "--path"],
                                     text=True).strip()
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        tasks = [pool.submit(record, binary, entry, corner) for entry in entries
                 if not args.devices or entry[0] in args.devices for corner in entry[-1]]
        failures = []
        for future in as_completed(tasks):
            try:
                future.result()
            except (RuntimeError, ValueError, subprocess.SubprocessError) as e:
                failures.append(str(e))
                print(str(e), flush=True)
        if failures:
            raise SystemExit(f"{len(failures)} reference files failed")


if __name__ == "__main__":
    main()
