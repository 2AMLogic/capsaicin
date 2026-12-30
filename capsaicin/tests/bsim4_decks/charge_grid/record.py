#!/usr/bin/env python3
"""Record the intrinsic or four-port catalogue grid with the repository's pinned oracle."""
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
READING = re.compile(r"^((?:@|v\(|imag\()[^\s=]+)\s*=\s*(\S+)\s*$")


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


def wrapper(device, w, l, corner):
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
    return library, f"{cell} w={w}{unit} l={l}{unit}", path


def solver_options(device):
    # The cold 16 V pair uses ngspice's default gmin stepping. The
    # behavioral drift network of the 20 V nFET uses a finer source ramp.
    steps = 200 if device.startswith("sky130_nfet_20v0") else 100
    return ("reltol=1e-8" if "g5v0d16v0" in device else
            f"reltol=1e-9 itl1=500 srcsteps={steps} gminsteps=0")


def deck(device, w, l, corner, temp, points, step_scale=1.0):
    library, call, path = wrapper(device, w, l, corner)
    sign = 1 if "nfet" in device else -1
    instances, print_lines, keys = [], [], []
    ports = {}
    for n, (vd, vg, vb) in enumerate(points):
        # Resolve the sharp C-V transition near zero. At several volts of
        # reverse bias, a larger step resolves attofarads in picocoulombs.
        step = step_scale * max(1e-6, abs(vb) * 1e-5)
        for suffix, offset in [("l", -step), ("m", 0), ("h", step)]:
            node = f"{n}{suffix}"
            instances.append(f"x{node} d{node} g{node} 0 b{node} {call}")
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
    return ((HERE / "intrinsic.sp.in").read_text().format(
        device=device, corner=corner, temp=temp, library=library,
        solver=solver_options(device),
        instances="\n".join(instances), observations="\n".join(print_lines)), keys, ports)


# At -40 C with every port at zero, the ramped solve leaves the MOSFET's drain
# and bulk a rounding error above its source at these corners of the n-channel
# 20 V device, across a jump of the C-V model. Without the ramp the oracle
# solves them to exactly zero, so that one bias has its own port deck
# (`docs/bsim4.md`). The deck must read `vds` and `vbs` as exactly zero.
UNRAMPED = {("sky130_nfet_20v0", "leak", -40), ("sky130_nfet_20v0", "wafer", -40)}


def port_deck(device, w, l, corner, temp, points):
    """Measure the four columns with independent copies at the same DC bias."""
    library, call, path = wrapper(device, w, l, corner)
    instances, observations, keys = [], [], []
    ports = {}
    for n, (vd, vg, vb) in enumerate(points):
        for drive in TERMINALS:
            pins = [f"{t}{n}{drive}" for t in TERMINALS]
            instances.append(f"x{n}{drive} {' '.join(pins)} {call}")
            # With D=S=B=0 no DC current crosses either block resistor.
            # Start the free internal nodes there so round-off in the DC solve
            # cannot choose the other side of the C-V jump at exactly zero.
            if device.endswith("_dss") and vd == vb == 0:
                internal = [f"x{n}{drive}.{node}" for node in ("d1", "s1")]
                instances.append(".nodeset " + " ".join(f"v({pin})=0" for pin in internal))
                observations.append("print " + " ".join(f"v({pin})" for pin in internal))
                ports.update({f"v({pin})": 0.0 for pin in internal})
            if device.startswith("sky130_") and vd == vb == 0:
                bulk = f"@m.x{n}{drive}.{path}[vbs]"
                observations.append("print " + bulk)
                ports[bulk] = 0.0
                if (device, corner, temp) in UNRAMPED and vg == 0:
                    drain = f"@m.x{n}{drive}.{path}[vds]"
                    observations.append("print " + drain)
                    ports[drain] = 0.0
            for t, pin, v in zip(TERMINALS, pins, (vd, vg, 0, vb)):
                instances.append(f"v{pin} {pin} 0 {v:.12g} ac {int(t == drive)}")
                ports[f"v({pin})"] = v
            observations.append("print " + " ".join(f"v({pin})" for pin in pins))
        keys.extend(f"imag(i(v{i}{n}{j}))" for i in TERMINALS for j in TERMINALS)
    solver = solver_options(device)
    if (device, corner, temp) in UNRAMPED and points == [(0, 0, 0)]:
        solver = solver.replace("srcsteps=200", "srcsteps=0")
    if device.startswith("sky130_"):
        solver += " noopiter"  # Start the substrate network at zero via source stepping.
    if "g5v0d16v0" in device:
        # Finer gmin steps run a zero-bias bulk down to exactly zero. The
        # default steps leave a residue of either sign, on either side of the
        # C-V jump there.
        solver += " itl1=1000 gminfactor=2"
    text = (HERE / "ports.sp.in").read_text().format(
        device=device, corner=corner, temp=temp, library=library, solver=solver,
        instances="\n".join(instances), biases="\n".join(observations),
        currents="\n".join("print " + " ".join(keys[k:k+4]) for k in range(0, len(keys), 4)))
    return text, keys, ports


def measure(binary, text, keys, ports, directory):
    path = directory / "measure.sp"
    path.write_text(text)
    run = subprocess.run([binary, "-n", "-b", path], cwd=directory, text=True,
                         capture_output=True, check=True)
    if not re.search(r"^No\. of Data Rows\s*:\s*1\s*$", run.stdout, re.MULTILINE):
        failed = [line for line in (run.stderr + run.stdout).splitlines() if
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
        tolerance = 0 if pin.startswith(("v(x", "@m")) else 1e-9
        if abs(readings[pin] - requested) > tolerance:
            raise ValueError(f"{pin}: measured {readings[pin]}, requested {requested}")
    return iter(readings[k] for k in keys)


def operating(sample):
    """The observation frame of ngspice's charges: the lower-potential
    terminal in its equivalent n-channel model is the operating source."""
    d, g, b, *charges = sample
    return [abs(d), g - min(d, 0.0), b - min(d, 0.0), *charges]


def batches(device, points, port_grid=False, corner=None, temp=None):
    # Solve a gate sweep at a time through the high-voltage drift networks,
    # and a body level at a time (65 points) for their port tables, where
    # loading the library dominates a small deck.
    # Independent copies at the other geometries fit into one operating point.
    size = len(points)
    if "20v0" in device or "16v0" in device:
        size = 65 if port_grid else 13
    split = [points[start:start + size] for start in range(0, len(points), size)]
    # One gate sweep of this port table (points 170 to 182) converges a point
    # at a time but not among the copies of a larger deck.
    if port_grid and (device, corner, temp) == ("sky130_nfet_20v0", "wafer", 125):
        split[2:] = [points[130:169], *[[p] for p in points[169:182]], points[182:]]
    if port_grid and (device, corner, temp) in UNRAMPED:
        split[:1] = [split[0][:1], split[0][1:]]
    return split


def intrinsic_row(values):
    low = list(islice(values, 7))
    middle = list(islice(values, 7 + len(PRINTED)))
    high = list(islice(values, 7))
    delta = [h - l for h, l in zip(operating(high), operating(low))]
    return middle, delta


def body_slopes(middle, delta):
    dd, dg, db = delta[:3]
    if abs(db) <= 1e-8:
        raise ValueError(f"unresolved intrinsic body step {db}")
    printed = middle[7:]
    return [(dq - printed[3*i]*dd - printed[3*i + 1]*dg) / db
            for i, dq in enumerate(delta[3:])]


def record(binary, entry, corner, port_grid):
    device, w, l, supply, _ = entry
    points = list(biases(supply))
    header = ["temp", "vd", "vg", "vb", *BIAS, *CHARGES, *PRINTED,
              "delta_vd_op", "delta_vg_op", "delta_vb_op", *["delta_" + q for q in CHARGES]]
    if port_grid:
        header = ["temp", "vd", "vg", "vb", *["c" + i + j for i in TERMINALS for j in TERMINALS],
                  *["half_c" + i + "b" for i in TERMINALS]]
    rows = [f"# ngspice-47 {device} {corner} W={w}um L={l}um", "\t".join(header)]
    with tempfile.TemporaryDirectory() as tmp:
        for temp in TEMPERATURES:
            for batch in batches(device, points, port_grid, corner, temp):
                try:
                    # At half the original body step for a port comparison,
                    # the second derivative estimate can distinguish a real
                    # printed-column discrepancy from finite-difference noise.
                    text, keys, ports = deck(device, w, l, corner, temp, batch,
                                             step_scale=0.5 if port_grid else 1.0)
                    charges = measure(binary, text, keys, ports, Path(tmp))
                    if port_grid:
                        text, keys, ports = port_deck(device, w, l, corner, temp, batch)
                        currents = measure(binary, text, keys, ports, Path(tmp))
                    for point in batch:
                        middle, delta = intrinsic_row(charges)
                        if port_grid:
                            caps = [-i / (2 * math.pi * 1e6) for i in islice(currents, 16)]
                            data = [*caps, *body_slopes(middle, delta)]
                        else:
                            data = middle + delta
                        rows.append("\t".join(f"{v:.14g}" for v in (temp, *point, *data)))
                except (RuntimeError, ValueError, subprocess.SubprocessError) as e:
                    raise RuntimeError(f"{device} {corner} {temp} {batch[0]}..{batch[-1]}: {e}") from e
    target = (HERE / "ports" if port_grid else HERE) / f"{device}_{corner}.tsv"
    with tempfile.TemporaryDirectory(dir=HERE) as stage:
        candidate = Path(stage) / target.name
        candidate.write_text("\n".join(rows) + "\n")
        candidate.replace(target)
    print(target.name, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("devices", nargs="*", help="catalogue names (default: all)")
    parser.add_argument("--ports", action="store_true", help="record the four-port AC reference")
    parser.add_argument("--half-step", action="store_true",
                        help="with --ports --deck, print the confirming body-step deck")
    parser.add_argument("--jobs", type=int, default=1)
    parser.add_argument("--deck", nargs=4, metavar=("DEVICE", "CORNER", "TEMP", "POINT"),
                        help="print the exact measurement deck containing point 1..195")
    args = parser.parse_args()
    if args.half_step and not (args.ports and args.deck):
        parser.error("--half-step requires --ports --deck")
    entries = list(catalogue())
    if args.deck:
        device, corner, temp, point = args.deck
        entry = next((e for e in entries if e[0] == device), None)
        if (entry is None or corner not in entry[-1] or temp not in ("-40", "27", "125")
                or not point.isdigit() or not 1 <= int(point) <= 195):
            parser.error("choose a catalogue device, its corner, a grid temperature and point 1..195")
        points = list(biases(entry[3]))
        selected = next(batch for batch in batches(device, points, args.ports, corner, int(temp))
                        if points[int(point) - 1] in batch)
        make_deck = port_deck if args.ports else deck
        inputs = (device, entry[1], entry[2], corner, int(temp), selected)
        text, _, _ = deck(*inputs, step_scale=0.5) if args.half_step else make_deck(*inputs)
        print(text, end="")
        return
    unknown = set(args.devices) - {e[0] for e in entries}
    if unknown:
        parser.error(f"unknown devices: {sorted(unknown)}")
    binary = subprocess.check_output([HERE.parents[3] / "tools/oracle/ngspice", "--path"],
                                     text=True).strip()
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        tasks = [pool.submit(record, binary, entry, corner, args.ports) for entry in entries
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
