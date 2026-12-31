#!/usr/bin/env python3
# Writes the decks of the sky130 RF cells that wire several FET wrappers
# directly to their own ports and, with the pinned ngspice
# (NGSPICE=/path/to/ngspice overrides it), their references. Run with
# CAPSAICIN_PDK_SKY130 set: `python3 -I update_rf_cells.py`.
import glob, math, os, re, subprocess, tempfile
D = os.path.dirname(os.path.abspath(__file__)) + "/"
NGSPICE = os.environ.get("NGSPICE") or subprocess.run(
    [D + "../../../../tools/oracle/ngspice", "--path"], capture_output=True, text=True, check=True).stdout.strip()
TMP = tempfile.mkdtemp()
PDK = os.environ["CAPSAICIN_PDK_SKY130"]
# The library, and the 20 V native device of one cell, which it leaves out.
LIBRARY = ['.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt'] + [
    f'.include "$CAPSAICIN_PDK_SKY130/cells/{d}/sky130_fd_pr__{d}__tt_discrete.corner.spice"'
    for d in ("nfet_20v0", "nfet_20v0_nvt")]
# A forward and a reverse point of `CONDUCTING_B`, in the n-channel frame.
BIASES = [(0.6, 0.9, -0.5), (-0.6, 1.2, -1.0)]
BODY_STEP = 1e-4
FREQUENCIES = [("", 1e6), ("_hf", 1e9)]


def logical_lines(path):
    out = []
    for line in open(path).read().splitlines():
        if line.startswith("+") and out:
            out[-1] += " " + line[1:]
        elif line.strip() and not line.lstrip().startswith("*"):
            out.append(line.strip())
    return [re.sub(r"\s*=\s*", "=", line) for line in out]


def subcircuits(path):
    found, name = {}, None
    for line in logical_lines(path):
        words = line.split()
        if words[0].lower() == ".subckt":
            ports = []
            for word in words[2:]:
                if "=" in word or word.lower().startswith("param"):
                    break
                ports.append(word)
            name = words[1]
            found[name] = (ports, [])
        elif words[0].lower() == ".ends":
            name = None
        elif name and words[0][0] != ".":
            found[name][1].append(words)
    return found


# The entry-point definitions of the library win over a per-size file's.
files = sorted(glob.glob(PDK + "/cells/rf_*/*.spice"))
subs, home = {}, {}
for path in [f for f in files if f.endswith("pm3.spice")] + [f for f in files if "pm3" not in f and "corner" not in f]:
    for name, body in subcircuits(path).items():
        if name not in subs:
            subs[name], home[name] = body, path
# The MOSFET each wrapper holds.
mosfets = {}
for path in glob.glob(PDK + "/cells/*/*.spice"):
    if "corner" not in path:
        for name, (_, body) in subcircuits(path).items():
            found = [w[0].lower() for w in body if w[0][0].lower() == "m"]
            if len(found) == 1:
                mosfets[name.lower()] = found[0]


def instance(words):
    end = max(i for i, w in enumerate(words) if "=" not in w)
    # The cells that write `mult` take its default of 1 inside an expression.
    params = re.sub(r"\{(\d+)\*mult\}", r"\1", " ".join(words[end + 1:]))
    assert "{" not in params, params
    return words[1:end], words[end], params


# Every cell whose elements are all FET wrappers on the cell's own ports.
CELLS = []
for name, (ports, body) in sorted(subs.items()):
    if not all(w[0][0].lower() == "x" for w in body):
        continue
    insts = [instance(w) for w in body]
    # SPICE names are not case-sensitive.
    lower = [p.lower() for p in ports]
    insts = [([n.lower() for n in nodes], sub, params) for nodes, sub, params in insts]
    if all(n in lower for nodes, _, _ in insts for n in nodes) and len(ports) == 4:
        CELLS.append((name, lower, insts))


def role(port):
    return {"d": "d", "g": "g"}.get(port[0], "s" if port in ("s", "source") else "b")


def points():
    n = 0
    for name, ports, insts in CELLS:
        roles = [role(p) for p in ports]
        assert sorted(roles) == ["b", "d", "g", "s"], (name, ports)
        sign = -1 if "pfet" in name else 1
        for vd, vg, vb in BIASES:
            n += 1
            volts = {"d": sign * vd, "g": sign * vg, "s": 0, "b": sign * vb}
            yield n, name, ports, roles, insts, sign, volts


def includes():
    paths = []
    for name, _, _ in CELLS:
        path = home[name]
        if not path.endswith("pm3.spice") and path not in paths:
            paths.append(path)
    return [f'.include "$CAPSAICIN_PDK_SKY130{p[len(PDK):]}"' for p in paths]


def ngspice(name, lines, control):
    path = os.path.join(TMP, name + ".sp")
    open(path, "w").write(os.path.expandvars("\n".join(lines + [".control"] + control + [".endc", ".end"]) + "\n"))
    r = subprocess.run([NGSPICE, "-n", "-b", path], capture_output=True, text=True, cwd=TMP)
    values = [float(l.split("=")[1]) for l in r.stdout.splitlines() if l.startswith(("@m", "real(", "imag("))]
    return values, r


def write(name, title, lines, keys, values):
    # For the model-card reader: the comparison stamps this diode itself.
    title = title + ["* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2"]
    open(D + name + ".sp", "w").write("\n".join(title + lines + [".end"]) + "\n")
    out = ["# ngspice-47, generated by update_rf_cells.py; do not edit by hand", "# tolerance: reltol=1e-3"]
    out += [f"@x{node}[{kind}] = {v:.15e}" for (node, kind), v in zip(keys, values)]
    open(D + name + ".expected", "w").write("\n".join(out) + "\n")
    print(name, len(values))


def ports_deck():
    lines, prints = LIBRARY + includes() + [".temp 27"], []
    for n, cell, ports, roles, _, _, volts in points():
        lines.append(f"* device x{n} {cell} {volts['d']:g} {volts['g']:g} {volts['b']:g}")
        for j in "dgsb":
            lines.append(f"x{n}{j} " + " ".join(f"{r}{n}{j}" for r in roles) + f" {cell}")
            for i in "dgsb":
                lines.append(f"v{i}{n}{j} {i}{n}{j} 0 {volts[i]:g} ac {int(i == j)}")
        prints += [(n, i, j) for i in "dgsb" for j in "dgsb"]
    control, keys, scale = ["set numdgt=15"], [], []
    for suffix, f in FREQUENCIES:
        control.append(f"ac lin 1 {f:g} {f:g}")
        for n, i, j in prints:
            control.append(f"print imag(i(v{i}{n}{j}))")
            keys.append((n, f"c{i}{j}{suffix}"))
            scale.append(-1 / (2 * math.pi * f))
            if suffix:
                control.append(f"print real(i(v{i}{n}{j}))")
                keys.append((n, f"g{i}{j}{suffix}"))
                scale.append(-1.0)
    values, r = ngspice("rf_cells", lines, control)
    assert len(values) == len(keys), r.stdout[-3000:] + r.stderr[-3000:]
    title = ["* Admittance of the pinned sky130 RF cells of directly connected wrappers,",
             "* by AC analysis at 1 MHz and 1 GHz.",
             "* reltol: 1e-3",
             "* C[i][j] = -imag(i(v<i>_<device><j>)) / (2 pi f), G[i][j] = -real(i(v<i>_<device><j>))."]
    write("rf_sky130_cells", title, lines, keys, [v * s for v, s in zip(values, scale)])


def standalone():
    """Each distinct wrapper call and bias of the cells, in order of first use."""
    seen = {}
    for _, _, ports, roles, insts, sign, volts in points():
        at = {p: volts[r] for p, r in zip(ports, roles)}
        for nodes, sub, params in insts:
            d, g, s, b = (at[x] for x in nodes)
            bias = tuple(round(v - s, 6) + 0.0 for v in (d, g, b))
            seen.setdefault((sub, params, bias), sign)
    return seen


def charges():
    lines, operating = LIBRARY + includes() + [".temp 27"], []
    for k, ((sub, params, (vd, vg, vb)), sign) in enumerate(standalone().items(), 1):
        for suffix, step in (("l", -BODY_STEP), ("m", 0), ("h", BODY_STEP),
                             ("j", -BODY_STEP / 2), ("k", BODY_STEP / 2)):
            node = f"{k}{suffix}"
            lines.append(f"x{node} d{node} g{node} s{node} b{node} {sub} {params}".rstrip())
            for i, v in zip("dgsb", (vd, vg, 0, vb + sign * step)):
                lines.append(f"v{i}{node} {i}{node} 0 {v:.10g}")
            mosfet = f"@m.x{node}.{mosfets[sub.lower()]}"
            kinds = [f"q{i}" for i in "dgsb"] + ["vds", "vgs", "vbs"]
            if suffix == "m":
                kinds += [f"c{i}{j}" for i in "dgb" for j in "dgb"] + [f"cs{j}" for j in "dgb"]
            operating += [(node, mosfet, kind) for kind in kinds]
    control = ["set numdgt=15", "op"] + [f"print {m}[{kind}]" for _, m, kind in operating]
    values, r = ngspice("rf_cells_charge", lines, control)
    assert len(values) == len(operating), r.stdout[-3000:] + r.stderr[-3000:]
    title = ["* Charges of the FETs of the pinned sky130 RF cells at five body biases.",
             "* reltol: 1e-3"]
    write("rf_sky130_cells_charge", title, lines, [(n, k) for n, _, k in operating], values)


print(len(CELLS), "cells", len(standalone()), "wrapper points")
ports_deck()
charges()
