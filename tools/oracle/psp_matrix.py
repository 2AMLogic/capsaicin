"""Read pinned ngspice output and compare the four-port PSP matrix tables."""

import math
import sys
from pathlib import Path

PORTS = "dgsb"
CLASSES = ("I",) * 4 + ("G",) * 16 + ("C",) * 16


def finite(token):
    value = float(token)
    if not math.isfinite(value):
        raise ValueError(f"non-finite value {token!r}")
    return value


def read_sources(lines, sources, components, where):
    """Collect one DC or AC analysis, requiring each source exactly once."""
    values = {}
    missing = sources.copy()
    while missing:
        fields = next(lines, "").split()
        if len(fields) != 3 or fields[1] != "=":
            raise ValueError(f"{where}: missing {min(missing)}")
        name, _, reading = fields
        parts = reading.split(",")
        if len(parts) != components:
            raise ValueError(f"{where}: still missing {min(missing)}, got {name} = {reading}")
        if name not in missing:
            raise ValueError(f"{where}: unexpected or repeated {name}")
        missing.remove(name)
        try:
            values[name] = complex(*(finite(part) for part in parts))
        except ValueError as error:
            raise ValueError(f"{where}: {name}: {error}") from error
    return values


def table(deck, output, frequency):
    """Yield complete rows in deck order. Only ngspice's banners are skipped."""
    devices = []
    points = []
    for line in deck:
        if line.startswith("N"):
            card, geometry, copy = line.split()[0][1:].split("_")
            if copy == "d":
                devices.append((card, geometry))
        elif line.startswith("echo point "):
            points.append(line.removeprefix("echo ").strip())

    def source(card, geometry, copy, port):
        if copy == port == "g":
            copy = "gg"
        return f"i(v{card}_{geometry}_{copy}_{port})"

    dc_sources = {source(c, g, "d", p) for c, g in devices for p in PORTS}
    ac_sources = {source(c, g, j, i) for c, g in devices for j in PORTS for i in PORTS}
    signals = (line.strip() for line in output if line.startswith(("point ", "i(")))
    for point in points:
        marker = next(signals, None)
        if marker != point:
            raise ValueError(f"expected {point!r}, got {marker!r}")
        dc = read_sources(signals, dc_sources, 1, f"{point} DC")
        ac = read_sources(signals, ac_sources, 2, f"{point} AC")
        _, temp, bias, vd, vg, vb = point.split()
        for card, geometry in devices:
            sign = -1 if card.startswith("p") else 1
            volts = [sign * finite(v) + 0.0 for v in (vd, vg, "0", vb)]
            currents = [-dc[source(card, geometry, "d", p)].real for p in PORTS]
            y = [ac[source(card, geometry, j, i)] for i in PORTS for j in PORTS]
            conductances = [-value.real for value in y]
            capacitances = [-value.imag / (math.tau * frequency) for value in y]
            yield " ".join([
                card, geometry, temp, bias, *(f"{v:g}" for v in volts),
                *(f"{v:.14e}" for v in currents + conductances + capacitances),
            ])
    extra = next(signals, None)
    if extra is not None:
        raise ValueError(f"unexpected output after the final point: {extra}")


def read_table(lines):
    rows = {}
    tolerances = {}
    for line in lines:
        if line.startswith("#"):
            continue
        fields = line.split()
        if fields and fields[0] in ("reltol", "floor"):
            *key, token = fields
            name = " ".join(key)
            value = finite(token)
            if value <= 0 or name in tolerances:
                raise ValueError(f"invalid or repeated tolerance: {line.strip()}")
            tolerances[name] = value
            continue
        if len(fields) != 44:
            raise ValueError(f"expected 44 fields: {line.strip()}")
        key = " ".join(fields[:4])
        if key in rows:
            raise ValueError(f"repeated point {key}")
        try:
            rows[key] = tuple(finite(token) for token in fields[4:])
        except ValueError as error:
            raise ValueError(f"{key}: {error}") from error
    return rows, tolerances


def compare(expected, candidate):
    reference, tolerances = read_table(expected)
    measured, _ = read_table(candidate)
    if tolerances.keys() != {"reltol", "floor I", "floor G", "floor C"}:
        raise ValueError("expected one relative tolerance and three floors")
    if not reference or reference.keys() != measured.keys():
        raise ValueError("reference and candidate must contain the same nonempty set of points")
    below = dict.fromkeys("IGC", 0)
    worst = dict.fromkeys("IGC", 0.0)
    for key, want in reference.items():
        got = measured[key]
        if got[:4] != want[:4]:
            raise ValueError(f"{key}: different bias voltages")
        for k, (kind, a, b) in enumerate(zip(CLASSES, got[4:], want[4:])):
            magnitude = max(abs(a), abs(b))
            if magnitude <= tolerances["floor " + kind]:
                below[kind] += 1
                continue
            error = abs(a - b) / magnitude
            worst[kind] = max(worst[kind], error)
            if error > tolerances["reltol"]:
                raise ValueError(f"{key}: {kind} entry {k}, got {a}, expected {b}, relative error {error:.4g}")
    print(f"{len(reference)} points")
    for kind in "IGC":
        count = len(reference) * CLASSES.count(kind)
        print(f"{kind}: {count} entries, {below[kind]} below the floor, largest relative error {worst[kind]:.3g}")


if __name__ == "__main__":
    command, first, second, *args = sys.argv[1:]
    try:
        with Path(first).open() as left, Path(second).open() as right:
            if command == "table":
                for row in table(left, right, finite(args[0])):
                    print(row)
            elif command == "compare":
                compare(left, right)
            else:
                sys.exit(f"unknown command {command!r}")
    except ValueError as error:
        sys.exit(f"psp-matrix: {error}")
