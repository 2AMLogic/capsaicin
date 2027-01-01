#!/usr/bin/env python3
"""Write the decks of tests/bsim4_cell_oracle.rs and their references.

Run from anywhere, with ngspice-47 as $CAPSAICIN_NGSPICE (or on the path) and
the pinned sky130 library in $CAPSAICIN_PDK_SKY130. Each deck holds one cell;
the script solves it at every `* point:` and prints the node voltages, the
source currents and nine quantities of every MOSFET.
"""

import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
PDK = os.environ["CAPSAICIN_PDK_SKY130"]
NGSPICE = os.environ.get("CAPSAICIN_NGSPICE", "ngspice")
QUANTITIES = "vth vgsteff vdsat vdseff isub id gm gds gmbs".split()
NATIVE = ["nfet_20v0", "nfet_20v0_nvt"]


def corner(device):
    return f"cells/{device}/sky130_fd_pr__{device}__tt_discrete.corner.spice"


def cell_file(cell):
    directory = cell.split("_21v")[0].split("_32v")[0]
    return f"cells/{directory}/sky130_fd_pr__{cell}.spice"


# The nets of the extracted cells: the drain, the gate, the two sources and the
# bulk, each None where the cell ties it to another.
def nets(cell):
    if cell.startswith("esd_"):
        return ["dw_n700_n714#", None, None, None, "subs"]
    if cell.startswith("rf_pfet"):
        return ["subs", "a_n600_n800#", "a_750_0#", "a_n658_0#", "dw_n1298_n1522#"]
    if cell.endswith("_iso"):
        return ["dw_n2476_n1400#", "a_n700_n800#", "a_1000_0#", "a_n826_0#", "subs"]
    return ["dw_n700_n714#", "a_n900_n1000#", "a_1050_0#", "a_n958_0#", "subs"]


def wrapper_of(cell):
    if cell.startswith("esd_"):
        return "nfet_20v0"
    for device in ["nfet_20v0_nvt", "nfet_20v0", "pfet_20v0"]:
        if device in cell:
            return device
    raise ValueError(cell)


# Drain, gate, first source, second source and bulk, in the n-channel frame:
# linear and saturated, high voltage, off, reverse body bias, unequal sources,
# reverse operation, and a drain below the bulk, where the diodes conduct
# forward.
POINTS = [
    (1, 5, 0, 0, 0),
    (10, 5, 0, 0, 0),
    (20, 10, 0, 0, 0),
    (10, 0, 0, 0, 0),
    (10, 5, 0, 0, -5),
    (10, 5, 0, 1, 0),
    (0, 5, 1, 1, 0),
    (-0.5, 5, 0, 0, 0),
]
ESD_POINTS = [(v, 0, 0, 0, 0) for v in (1, 5, 10, 20, -0.5)] + [(10, 0, 0, 0, -5)]


def extracted(cell):
    names = nets(cell)
    wrapper = wrapper_of(cell)
    sign = -1 if wrapper.startswith("pfet") else 1
    used = [(i, net) for i, net in enumerate(names) if net is not None]
    sources = [(f"v{i}", net) for i, net in used]
    points = ESD_POINTS if cell.startswith("esd_") else POINTS
    points = [[sign * p[i] for i, _ in used] for p in points]
    devices = NATIVE if wrapper != "pfet_20v0" else ["pfet_20v0"]
    # The isolated cells hold the base wrapper and its card.
    includes = [corner(d) for d in devices] + [cell_file(cell)]
    fets = [f"m.x{i}.m1" for i in range(2)]
    inner = [f"x{i}.d1" for i in range(2)]
    return [], sources, includes, fets, inner, points


def mcm04():
    cell = "sky130_fd_pr__rf_pfet_01v8_mcM04W5p00L0p15"
    calls = [f"x1 d g s bk {cell}"]
    sources = [("vd", "d"), ("vg", "g"), ("vs", "s"), ("vbk", "bk")]
    points = [
        [-1.8, -1.2, 0, 0.5],
        [-0.05, -1.8, 0, 0],
        [-1.8, 0, 0, 0],
        [-0.9, -0.9, -0.3, 0],
        [0, -1.8, -1.8, 0],
        [1.8, -1.2, 0, 0],
    ]
    includes = [f"cells/rf_pfet_01v8/{cell}.spice"]
    fets = [f"m.x1.x{i}.msky130_fd_pr__pfet_01v8" for i in range(4)]
    return calls, sources, includes, fets, ["x1.w_n10_0#"], points


def nvt_breakdown(section, celsius):
    """The instance of the default grid each grid deck of the DC comparison
    leaves out, at that deck's corner and temperature."""
    calls = ["x1 d g 0 b sky130_fd_pr__nfet_20v0_nvt"]
    sources = [("vd", "d"), ("vg", "g"), ("vb", "b")]
    includes = [corner(d).replace("__tt_", f"__{section}_") for d in NATIVE]
    deck = calls, sources, includes, ["m.x1.m1"], ["x1.d1"], [[20, 0, -20]]
    return (*deck, section, celsius)


def pfet_breakdown():
    """Points of the default grid solved at tighter tolerances than the grid
    decks' references. At the first two the wrapper's diodes `dnw1` and `dnw2`
    both conduct past breakdown (`dnw2` 8.3 mA and 1.3 mA); the third is a
    control, both at picoamperes; at the fourth only `dnw1` conducts (81 mA,
    `dnw2` 26 pA)."""
    calls = ["x1 d g 0 b sky130_fd_pr__pfet_20v0"]
    sources = [("vd", "d"), ("vg", "g"), ("vb", "b")]
    includes = [corner("pfet_20v0")]
    points = [
        [-15, -1.666666667, 20],
        [-20, -20, 20],
        [-5, -10, 20],
        [-20, -10, 12],
    ]
    return calls, sources, includes, ["m.x1.m1"], ["x1.d1"], points


# The iteration tolerances of the oracle.
TIGHT = "reltol=1e-9 abstol=1e-14 vntol=1e-12"
# The floating bulk of `mcM04` is set by picoampere leakage. At `TIGHT`,
# ngspice-47 reports convergence at some points with that node 70 mV from where
# its own currents balance: pin the node with a source and read the current,
# 53 pA at its answer with Vd = -1.8 V and the gate at 0 V, 5e-18 A at the one
# it gives at `reltol = 1e-6`, which is used here.
FLOATING = "reltol=1e-6 abstol=1e-14 vntol=1e-9"


def decks():
    for cell in [
        "esd_rf_nfet_20v0_hbm_21vW60p00",
        "esd_rf_nfet_20v0_hbm_32vW60p00",
        "esd_rf_nfet_20v0_iec_21vW60p00",
        "esd_rf_nfet_20v0_iec_32vW60p00",
        "rf_nfet_20v0_aup",
        "rf_nfet_20v0_noptap_iso",
        "rf_nfet_20v0_nvt_noptap_iso",
        "rf_nfet_20v0_nvt_withptap_iso",
        "rf_nfet_20v0_withptap",
        "rf_nfet_20v0_withptap_iso",
        "rf_pfet_20v0_withptap",
    ]:
        yield cell, extracted(cell)
    yield "rf_pfet_01v8_mcM04W5p00L0p15", mcm04()
    yield "pfet_20v0_grid_breakdown", pfet_breakdown()
    for suffix, section, celsius in [
        ("", "tt", 27),
        ("_fs", "fs", 27),
        ("_sf", "sf", 27),
        ("_tt_cold", "tt", -40),
        ("_tt_hot", "tt", 125),
    ]:
        yield f"nfet_20v0_nvt_grid_breakdown{suffix}", nvt_breakdown(section, celsius)


def main():
    version = subprocess.run(
        [NGSPICE, "--version"], capture_output=True, text=True, check=True
    ).stdout
    if "ngspice-47" not in version:
        sys.exit("ngspice-47 is the pinned oracle")
    for name, (calls, sources, includes, fets, inner, points, *at) in decks():
        section, celsius = at or ("tt", 27)
        lines = [
            f"* {name}: written by update_cells.py; do not edit by hand",
            f'.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" {section}',
        ]
        lines += [f'.include "$CAPSAICIN_PDK_SKY130/{f}"' for f in includes]
        options = FLOATING if "mcM04" in name else TIGHT
        lines += [f".temp {celsius}", f".options {options}"]
        lines += calls
        lines += [f"{source} {net} 0 0" for source, net in sources]
        lines += ["* point: " + " ".join(f"{v:g}" for v in p) for p in points]
        (HERE / f"{name}.sp").write_text("\n".join(lines) + "\n")

        observables = [f"@{fet}[{q}]" for fet in fets for q in QUANTITIES]
        observables += [f"v({node})" for node in inner]
        observables += [f"i({source})" for source, _ in sources]
        control = ["set numdgt=16"]
        for index, point in enumerate(points):
            control += [f"alter {s} dc = {v:g}" for (s, _), v in zip(sources, point)]
            control += ["op", f"echo point {index}"]
            control += [f"print {o}" for o in observables]
        deck = [l.replace("$CAPSAICIN_PDK_SKY130", PDK) for l in lines]
        deck += [".control", *control, "quit", ".endc", ".end"]
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "deck.sp"
            path.write_text("\n".join(deck) + "\n")
            run = subprocess.run(
                [NGSPICE, "-b", str(path)],
                capture_output=True,
                text=True,
                timeout=300,
                cwd=work,
            )
        expected = [
            "# ngspice-47, generated by update_cells.py; do not edit by hand",
        ]
        blocks = {}
        index = None
        for line in run.stdout.splitlines():
            if line.startswith("point "):
                index = int(line.split()[1])
                blocks[index] = {}
            elif " = " in line and index is not None:
                key, value = line.split(" = ", 1)
                key = key.strip()
                # ngspice prints `x0.d1 = v` for `v(x0.d1)`.
                if key.endswith("#branch"):
                    key = f"i({key[: -len('#branch')]})"
                elif not key.startswith(("@", "v(", "i(")):
                    key = f"v({key})"
                blocks[index][key] = value.strip()
        for index in range(len(points)):
            block = blocks.get(index, {})
            missing = [o for o in observables if o.lower() not in block]
            if missing:
                sys.exit(f"{name} point {index}: no {missing[0]}\n{run.stdout[-3000:]}\n{run.stderr[-3000:]}")
            expected.append(f"# point {index}")
            expected += [f"{o.lower()} = {block[o.lower()]}" for o in observables]
        (HERE / f"{name}.expected").write_text("\n".join(expected) + "\n")
        print(name, len(points), "points")


if __name__ == "__main__":
    main()
