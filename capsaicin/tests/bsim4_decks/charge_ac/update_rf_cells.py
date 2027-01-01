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


def ngspice(name, lines, control, hsa=False):
    """With `hsa`, under HSPICE compatibility, which the `aF` cells need: they
    bin on the width per finger."""
    path = os.path.join(TMP, name + ".sp")
    open(path, "w").write(os.path.expandvars("\n".join(lines + [".control"] + control + [".endc", ".end"]) + "\n"))
    cwd, flags = TMP, ["-n"]
    if hsa:
        cwd, flags = os.path.join(TMP, "hsa"), []
        os.makedirs(cwd, exist_ok=True)
        open(os.path.join(cwd, ".spiceinit"), "w").write("set ngbehavior=hsa\n")
    r = subprocess.run([NGSPICE] + flags + ["-b", path], capture_output=True, text=True, cwd=cwd)
    values = [float(l.split("=")[1]) for l in r.stdout.splitlines() if l.startswith(("@m", "real(", "imag("))]
    return values, r


def write(name, title, lines, keys, values):
    out = ["# ngspice-47, generated by update_rf_cells.py; do not edit by hand", "# tolerance: reltol=1e-3"]
    for (node, kind), v in zip(keys, values):
        if not math.isfinite(v):
            raise ValueError(f"{name}: nonfinite @x{node}[{kind}] = {v}")
        out.append(f"@x{node}[{kind}] = {v:.15e}")
    # For the model-card reader: the comparison stamps this diode itself.
    title = title + ["* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2"]
    open(D + name + ".sp", "w").write("\n".join(title + lines + [".end"]) + "\n")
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


def charge_copies(name, calls, heading, extra, hsa=False):
    lines, operating = LIBRARY + extra + [".temp 27"], []
    for k, ((sub, params, (vd, vg, vb)), sign) in enumerate(calls.items(), 1):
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
    values, r = ngspice(name, lines, control, hsa)
    assert len(values) == len(operating), r.stdout[-3000:] + r.stderr[-3000:]
    title = [heading, "* reltol: 1e-3"] + ["* ngbehavior: hsa"] * hsa
    write(name, title, lines, [(n, k) for n, _, k in operating], values)


def charges():
    charge_copies("rf_sky130_cells_charge", standalone(),
                  "* Charges of the FETs of the pinned sky130 RF cells at five body biases.",
                  includes())


def evaluate(params):
    """The products in braces of the `aF` cells, with `mult` at its default."""
    def value(m):
        expression = m.group(1).replace("mult", "1")
        assert re.fullmatch(r"[0-9.()*/]+", expression), expression
        return f"{eval(expression):.10g}"
    return re.sub(r"\{([^}]*)\}", value, params)


def wrappers(name, nodes, path):
    """The FET wrappers of the cell `name`, whose ports are wired to `nodes`:
    (instance path, terminal nodes, wrapper, parameters)."""
    ports, body = subs[name]
    wired = {p.lower(): n for p, n in zip(ports, nodes)}
    for words in body:
        # The cells' own resistors and capacitors.
        if words[0][0].lower() != "x":
            continue
        end = max(i for i, w in enumerate(words) if "=" not in w)
        inst, sub = words[0].lower(), words[end]
        inner = [wired.get(n.lower(), f"{path}.{n.lower()}") for n in words[1:end]]
        # Four terminals, and no cell below a cell.
        assert len(inner) == 4 and sub not in subs, (name, inst)
        yield f"{path}.{inst}", inner, sub, evaluate(" ".join(words[end + 1:]))


def port_voltage(port, vd, vg, vb):
    port = port.lower()
    if port == "psub":
        return vb
    return {"d": vd, "g": vg, "s": 0, "b": vb}[port[0]]


# The subcircuits with a node inside (`INTERNAL_NODES` of `cells.rs`) that the
# oracle refuses, each with its message: the layout check cells wire five nodes
# to `aF` cells of four ports.
REFUSED = {
    "rf_aura_blocking": "Too many parameters for subcircuit type",
    "rf_aura_drc_flag_check": "Too many parameters for subcircuit type",
    "rf_aura_lvs_drc": "Too many parameters for subcircuit type",
}
REFUSED = {"sky130_fd_pr__" + name: message for name, message in REFUSED.items()}
# The other subcircuits with a node inside.
INNER = [n for n in sorted(subs) if re.search(
    r"rf_(nfet_01v8_lvt_(aF\w+|aM02W5p00L0p25$)|pfet_01v8_(mvt_)?aF\d+W\w+|pfet_01v8_mcM04W5p00\w+"
    r"|nfet_20v0_(nvt_aup|zvt_withptap)$)", n)
    and n not in {c for c, _, _ in CELLS} and n not in REFUSED]


def inner_includes(names):
    paths = []
    for name in names:
        if not home[name].endswith("pm3.spice"):
            paths.append(home[name])
    return [f'.include "$CAPSAICIN_PDK_SKY130{p[len(PDK):]}"' for p in paths]


def refused():
    """Holds each refusal to its message and lists them."""
    out = ["# ngspice-47, generated by update_rf_cells.py; do not edit by hand"]
    for name, message in REFUSED.items():
        ports = subs[name][0]
        lines = ["refused"] + LIBRARY + inner_includes([name])
        lines.append("x1 " + " ".join(f"n{i}" for i in range(len(ports))) + f" {name}")
        lines += [f"v{i} n{i} 0 0" for i in range(len(ports))]
        # The message is the same under either mode.
        values, r = ngspice("refused", lines, ["op"], hsa=True)
        output = r.stdout + r.stderr
        assert message in output, (name, output[-3000:])
        out.append(f"{name}: {message}")
        print(name, "refused by the oracle:", message)
    open(D + "rf_sky130_inner.refused", "w").write("\n".join(out) + "\n")


def inner(deck, cells, hsa):
    lines, operating, found = LIBRARY + inner_includes(cells) + [".temp 27"], [], []
    n = 0
    for name in cells:
        ports, sign = subs[name][0], -1 if "pfet" in name else 1
        for vd, vg, vb in BIASES:
            n += 1
            tops = [f"n{n}_{p.lower()}" for p in ports]
            lines.append(f"* device x{n} {name}")
            lines.append(f"x{n} " + " ".join(tops) + f" {name}")
            for port, top in zip(ports, tops):
                lines.append(f"v{top} {top} 0 {sign * port_voltage(port, vd, vg, vb):g}")
            for k, (path, nodes, sub, params) in enumerate(wrappers(name, tops, f"x{n}")):
                found.append((f"{n}_{k}", path, nodes, sub, params, sign))
    for label, path, nodes, sub, _, _ in found:
        operating += [(label, f"v{i}", node) for i, node in zip("dgsb", nodes)]
        mosfet = f"@m.{path}.{mosfets[sub.lower()]}"
        operating += [(label, kind, f"{mosfet}[{kind}]") for kind in ("vds", "vgs", "vbs")]
    control = ["set numdgt=15", "option reltol=1e-7", "op", "print all"]
    control += [f"print {what}" for _, _, what in operating if what.startswith("@")]
    _, r = ngspice(deck, ["inner"] + lines, control, hsa)
    printed = dict(l.split(" = ") for l in r.stdout.splitlines() if l.count(" = ") == 1)
    missing = [w for _, _, w in operating if w not in printed]
    assert not missing, (missing[:5], r.stdout[-3000:], r.stderr[-3000:])
    values = [float(printed[what]) for _, _, what in operating]
    title = ["* The FETs of the pinned sky130 RF cells with a node inside: the voltages",
             "* of their wrappers' terminals and their intrinsic biases, at DC.",
             "* reltol: 1e-3"] + ["* ngbehavior: hsa"] * hsa
    write(deck, title, lines, [(label, kind) for label, kind, _ in operating], values)

    at = {(label, kind): v for (label, kind, _), v in zip(operating, values)}
    seen = {}
    for label, _, _, sub, params, sign in found:
        vd, vg, vs, vb = (at[label, f"v{i}"] for i in "dgsb")
        # Ten significant digits, as the copies' sources are written: rounding
        # to decimal places would turn a tiny reverse `vds` into zero.
        bias = tuple(float(f"{v - vs:.10g}") for v in (vd, vg, vb))
        seen.setdefault((sub, params, bias), sign)
    print(len(found), "wrappers in the cells,", len(seen), "distinct points")
    charge_copies(deck + "_charge", seen,
                  "* Charges of the FETs of the pinned sky130 RF cells with a node inside.",
                  inner_includes([]), hsa)

def pinned_nodes(name):
    """The nodes of a cell that only gates, or only bodies, of its wrappers
    reach, each with that terminal: no current or only leakage sets their
    voltage."""
    ports, body = subs[name]
    ports = [p.lower() for p in ports]
    uses = {}
    for words in body:
        if words[0][0].lower() == "x":
            nodes = [(n, "dgsb"[t]) for t, n in enumerate(words[1:5])]
        else:
            nodes = [(n, "") for n in words[1:3]]
        for node, terminal in nodes:
            uses.setdefault(node.lower(), set()).add(terminal)
    return [(n, "v" + min(t)) for n, t in uses.items()
            if n not in ports and t in ({"g"}, {"b"})]


def dc_voltage(n, node, kind):
    """The voltage at point `n` of `rf_sky130_inner` of the terminal `kind` of
    the first wrapper."""
    key = f"@x{n}_0[{kind}] = "
    return next(float(l[len(key):]) for l in open(D + "rf_sky130_inner.expected") if l.startswith(key))


def inner_ac(deck, cells, hsa):
    """The port admittance of each cell with its internal nodes free: one copy
    of the cell for each excited port, at the DC deck's voltages and settings.
    The reference also holds the operating point of every copy."""
    lines, copies, found = LIBRARY + inner_includes(cells) + [".temp 27"], [], []
    n = 0
    for name in cells:
        ports, sign = subs[name][0], -1 if "pfet" in name else 1
        ports = [p.lower() for p in ports]
        for vd, vg, vb in BIASES:
            n += 1
            lines.append(f"* device x{n} {name}")
            for j, driven in enumerate(ports):
                tops = [f"n{n}_{j}_{p}" for p in ports]
                lines.append(f"x{n}_{j} " + " ".join(tops) + f" {name}")
                for i, (port, top) in enumerate(zip(ports, tops)):
                    volts = sign * port_voltage(port, vd, vg, vb)
                    lines.append(f"v{top} {top} 0 {volts:g} ac {int(i == j)}")
                # A DC path that is open at both frequencies.
                for node, kind in pinned_nodes(name):
                    lines.append(f"l{n}_{j} x{n}_{j}.{node} p{n}_{j} 1e12")
                    lines.append(f"vp{n}_{j} p{n}_{j} 0 {dc_voltage(n, node, kind):.10g}")
                for k, (path, nodes, sub, _) in enumerate(wrappers(name, tops, f"x{n}_{j}")):
                    found.append((f"{n}_{j}_{k}", path, nodes, sub))
            copies.append((n, ports))
    operating = []
    for label, path, nodes, sub in found:
        operating += [(label, f"v{i}", node) for i, node in zip("dgsb", nodes)]
        mosfet = f"@m.{path}.{mosfets[sub.lower()]}"
        operating += [(label, kind, f"{mosfet}[{kind}]") for kind in ("vds", "vgs", "vbs")]
    # `ac` solves its own operating point, and `keepopinfo` keeps it. A node
    # with no way to a port need not rest where `op` puts it, so both
    # frequencies are one analysis and the point is read from it.
    control = ["set numdgt=15", "option reltol=1e-7", "option keepopinfo",
               # Points 0 and 3 are the two frequencies.
               "ac dec 1 1e6 1e9"]
    keys, scale = [], []
    for k, (suffix, f) in zip((0, 3), FREQUENCIES):
        for n, ports in copies:
            for i in ports:
                for j, driven in enumerate(ports):
                    current = f"i(vn{n}_{j}_{i})"
                    control.append(f"print imag({current}[{k}])")
                    keys.append((n, f"c{i}_{driven}{suffix}"))
                    scale.append(-1 / (2 * math.pi * f))
                    if suffix:
                        control.append(f"print real({current}[{k}])")
                        keys.append((n, f"g{i}_{driven}{suffix}"))
                        scale.append(-1.0)
    control += ["echo the operating point", "setplot op1", "print all"]
    control += [f"print {what}" for _, _, what in operating if what.startswith("@")]
    _, r = ngspice(deck, ["inner"] + lines, control, hsa)
    parts = r.stdout.split("the operating point\n")
    assert len(parts) == 2, r.stdout[-3000:] + r.stderr[-3000:]
    ac, op = parts
    values = [float(l.split("=")[1]) for l in ac.splitlines() if l.startswith(("real(", "imag("))]
    assert len(values) == len(keys), r.stdout[-3000:] + r.stderr[-3000:]
    printed = dict(l.split(" = ") for l in op.splitlines() if l.count(" = ") == 1)
    missing = [w for _, _, w in operating if w not in printed]
    assert not missing, (missing[:5], r.stdout[-3000:], r.stderr[-3000:])
    title = ["* The admittance of the pinned sky130 RF cells with a node inside, by AC",
             "* analysis at 1 MHz and 1 GHz, and the operating point of each copy.",
             "* reltol: 1e-3",
             "* C[i][j] = -imag(i(v<i>)) / (2 pi f), G[i][j] = -real(i(v<i>)), port j driven."
             ] + ["* ngbehavior: hsa"] * hsa
    write(deck, title, lines,
          [(label, kind) for label, kind, _ in operating] + keys,
          [float(printed[what]) for _, _, what in operating]
          + [v * s for v, s in zip(values, scale)])


print(len(CELLS), "cells", len(standalone()), "wrapper points")
ports_deck()
charges()
refused()
# The `aF` cells bin on the width per finger, which takes HSPICE compatibility;
# the extracted cells and their 20 V devices load without it.
inner("rf_sky130_inner", [n for n in INNER if "_aF" not in n], False)
inner("rf_sky130_inner_af", [n for n in INNER if "_aF" in n], True)
inner_ac("rf_sky130_inner_ac", [n for n in INNER if "_aF" not in n], False)
inner_ac("rf_sky130_inner_af_ac", [n for n in INNER if "_aF" in n], True)
