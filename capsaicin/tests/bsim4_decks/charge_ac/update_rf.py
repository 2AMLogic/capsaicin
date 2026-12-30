#!/usr/bin/env python3
# Writes the decks of the sky130 RF FETs with a gate-resistance network
# (`rgatemod = 3`) and, with the pinned ngspice (NGSPICE=/path/to/ngspice
# overrides it), their references. Run with CAPSAICIN_PDK_SKY130 set:
# `python3 -I update_rf.py`.
import math, os, subprocess, tempfile
D = os.path.dirname(os.path.abspath(__file__)) + "/"
NGSPICE = os.environ.get("NGSPICE") or subprocess.run(
    [D + "../../../../tools/oracle/ngspice", "--path"], capture_output=True, text=True, check=True).stdout.strip()
TMP = tempfile.mkdtemp()
LIBRARY = ['.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt', ".temp 27"]
# The seven points of `CONDUCTING_B` of `update_ac.py`, in the n-channel frame.
BIASES = [(0.05, 1.2, -0.001), (0.6, 0.9, -0.5), (1.8, 1.2, -0.001), (1.8, 1.8, -0.9),
          (1.2, 0.5, -0.001), (-0.6, 1.2, -1.0), (-1.2, 1.8, -1.5)]
BODY_STEP = 1e-4
# The capacitance is taken at the first frequency; at the second the gate
# resistances show, and the whole admittance is compared.
FREQUENCIES = [("", 1e6), ("_hf", 1e9)]
# Cell, sign and call: all 30 single-MOSFET core subcircuits of the four
# `_b.pm3.spice` files (the library's calls), and one call over two fingers.
CELLS = [
    ("sky130_fd_pr__rf_nfet_01v8_bM02", 1,
     "ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=72.80 nrs=36.40"),
    ("sky130_fd_pr__rf_pfet_01v8_bM02", -1,
     "ad=0.231 pd=1.93 as=0.462 ps=3.86 w=1.65 l=0.15 m=2 nrd=240.00 nrs=120.00"),
    ("sky130_fd_pr__rf_nfet_g5v0d10v5_bM04", 1,
     "ad=0.421 pd=3.29 as=0.63 ps=4.935 w=3.01 l=0.50 m=4 nrd=40.44 nrs=26.96"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM04", 1, "w=1.65 l=0.15 m=4"),
    ("sky130_fd_pr__rf_nfet_01v8_bM02", 1,
     "ad=0.462 pd=3.86 as=0.693 ps=5.79 w=1.65 l=0.18 nf=2 m=1 nrd=36.40 nrs=24.27"),
    ("sky130_fd_pr__rf_nfet_01v8_bM04", 1,
     "ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=72.80 nrs=48.53"),
    ("sky130_fd_pr__rf_pfet_01v8_bM04", -1,
     "ad=0.231 pd=1.93 as=0.347 ps=2.90 w=1.65 l=0.15 m=4 nrd=240.00 nrs=160.00"),
    ("sky130_fd_pr__rf_nfet_g5v0d10v5_bM02", 1,
     "ad=0.42 pd=3.29 as=0.84 ps=6.58 w=3.01 l=0.50 m=2 nrd=40.44 nrs=20.22"),
    ("sky130_fd_pr__rf_nfet_g5v0d10v5_bM10", 1,
     "ad=0.421 pd=3.29 as=0.51 ps=3.948 w=3.01 l=0.50 m=10 nrd=40.44 nrs=33.70"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM02", 1,
     "w=1.65 l=0.15 m=2"),
    ("sky130_fd_pr__rf_nfet_01v8_bM02W3p00", 1,
     "ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=40.44 nrs=20.22"),
    ("sky130_fd_pr__rf_nfet_01v8_bM02W5p00", 1,
     "ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=24.27 nrs=12.13"),
    ("sky130_fd_pr__rf_nfet_01v8_bM04W3p00", 1,
     "ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=40.44 nrs=26.96"),
    ("sky130_fd_pr__rf_nfet_01v8_bM04W5p00", 1,
     "ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=24.27 nrs=16.18"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM02W3p00", 1,
     "w=3.00 l=0.15 m=2"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00", 1,
     "l=0.15 m=2"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p18", 1,
     "m=2"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM02W5p00L0p25", 1,
     "m=2"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM04W3p00", 1,
     "w=3.00 l=0.15 m=4"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00", 1,
     "l=0.15 m=4"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p18", 1,
     "m=4"),
    ("sky130_fd_pr__rf_nfet_01v8_lvt_bM04W5p00L0p25", 1,
     "m=4"),
    ("sky130_fd_pr__rf_nfet_g5v0d10v5_bM02W5p00", 1,
     "ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.50 m=2 nrd=24.267 nrs=12.133"),
    ("sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W5p00", 1,
     "ad=0.707 pd=5.33 as=1.06 ps=7.995 l=0.50 m=4 nrd=24.267 nrs=16.178"),
    ("sky130_fd_pr__rf_nfet_g5v0d10v5_bM04W7p00", 1,
     "ad=0.993 pd=7.37 as=1.49 ps=11.055 l=0.50 m=4 nrd=17.33 nrs=11.56"),
    ("sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W5p00", 1,
     "ad=0.707 pd=5.33 as=0.85 ps=6.396 l=0.50 m=10 nrd=24.27 nrs=20.22"),
    ("sky130_fd_pr__rf_nfet_g5v0d10v5_bM10W7p00", 1,
     "ad=0.993 pd=7.37 as=1.19 ps=8.844 l=0.50 m=10 nrd=17.33 nrs=14.44"),
    ("sky130_fd_pr__rf_pfet_01v8_bM02W3p00", -1,
     "ad=0.421 pd=3.29 as=0.843 ps=6.58 l=0.15 m=2 nrd=133.33 nrs=66.67"),
    ("sky130_fd_pr__rf_pfet_01v8_bM02W5p00", -1,
     "ad=0.707 pd=5.33 as=1.414 ps=10.66 l=0.15 m=2 nrd=80.00 nrs=40.00"),
    ("sky130_fd_pr__rf_pfet_01v8_bM04W3p00", -1,
     "ad=0.421 pd=3.29 as=0.632 ps=4.94 l=0.15 m=4 nrd=133.33 nrs=88.89"),
    ("sky130_fd_pr__rf_pfet_01v8_bM04W5p00", -1,
     "ad=0.707 pd=5.33 as=1.061 ps=8.00 l=0.15 m=4 nrd=80.00 nrs=53.33"),
]


def points():
    n = 0
    for cell, sign, call in CELLS:
        for bias in BIASES:
            n += 1
            yield n, cell, sign, call, [sign * v for v in bias]


def ngspice(name, lines, control):
    path = os.path.join(TMP, name + ".sp")
    open(path, "w").write(os.path.expandvars("\n".join(lines + [".control"] + control + [".endc", ".end"]) + "\n"))
    r = subprocess.run([NGSPICE, "-n", "-b", path], capture_output=True, text=True, cwd=TMP)
    values = [float(l.split("=")[1]) for l in r.stdout.splitlines() if l.startswith(("@m", "real(", "imag("))]
    return values, r


def write(name, title, lines, keys, values):
    open(D + name + ".sp", "w").write("\n".join(title + lines + [".end"]) + "\n")
    out = ["# ngspice-47, generated by update_rf.py; do not edit by hand", "# tolerance: reltol=1e-3"]
    out += [f"@x{node}[{kind}] = {v:.15e}" for (node, kind), v in zip(keys, values)]
    open(D + name + ".expected", "w").write("\n".join(out) + "\n")
    print(name, len(values))


def ports():
    lines, prints = list(LIBRARY), []
    for n, cell, sign, call, [vd, vg, vb] in points():
        lines.append(f"* device x{n} {cell} {vd:g} {vg:g} {vb:g}")
        for j in "dgsb":
            lines.append(f"x{n}{j} d{n}{j} g{n}{j} s{n}{j} b{n}{j} {cell} {call}")
            for i, v in zip("dgsb", (vd, vg, 0, vb)):
                lines.append(f"v{i}{n}{j} {i}{n}{j} 0 {v:g} ac {int(i == j)}")
        prints += [(n, i, j) for i in "dgsb" for j in "dgsb"]
    control, keys, scale = ["set numdgt=15"], [], []
    for suffix, f in FREQUENCIES:
        control.append(f"ac lin 1 {f:g} {f:g}")
        for n, i, j in prints:
            # The source's current flows out of the wrapper.
            control.append(f"print imag(i(v{i}{n}{j}))")
            keys.append((n, f"c{i}{j}{suffix}"))
            scale.append(-1 / (2 * math.pi * f))
            if suffix:
                control.append(f"print real(i(v{i}{n}{j}))")
                keys.append((n, f"g{i}{j}{suffix}"))
                scale.append(-1.0)
    values, r = ngspice("rf", lines, control)
    assert len(values) == len(keys), r.stdout[-3000:] + r.stderr[-3000:]
    title = ["* Admittance of the pinned sky130 RF wrappers by AC analysis at 1 MHz and 1 GHz.",
             "* reltol: 1e-3",
             "* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), G[i][j] = -real(i(v<i>_<device><j>))."]
    write("rf_sky130", title, lines, keys, [v * s for v, s in zip(values, scale)])


def charges():
    lines, operating = list(LIBRARY), []
    for n, cell, sign, call, [vd, vg, vb] in points():
        for suffix, step in (("l", -BODY_STEP), ("m", 0), ("h", BODY_STEP),
                             ("j", -BODY_STEP / 2), ("k", BODY_STEP / 2)):
            node = f"{n}{suffix}"
            lines.append(f"x{node} d{node} g{node} s{node} b{node} {cell} {call}")
            for i, v in zip("dgsb", (vd, vg, 0, vb + sign * step)):
                lines.append(f"v{i}{node} {i}{node} 0 {v:.10g}")
            # The MOSFET inside a fixed-width core takes the name of its base cell.
            mosfet = f"@m.x{node}.m{cell.lower()}"
            kinds = [f"q{i}" for i in "dgsb"] + ["vds", "vgs", "vbs"]
            if suffix == "m":
                kinds += [f"c{i}{j}" for i in "dgb" for j in "dgb"] + [f"cs{j}" for j in "dgb"]
            operating += [(node, mosfet, kind) for kind in kinds]
    control = ["set numdgt=15", "op"] + [f"print {m}[{kind}]" for _, m, kind in operating]
    values, r = ngspice("rf_charge", lines, control)
    assert len(values) == len(operating), r.stdout[-3000:] + r.stderr[-3000:]
    title = ["* Charges of the pinned sky130 RF FETs at five body biases.", "* reltol: 1e-3"]
    write("rf_sky130_charge", title, lines, [(n, k) for n, _, k in operating], values)


ports()
charges()
