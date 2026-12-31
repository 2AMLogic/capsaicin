"""Provide the original ASAP7 r1p7 cards and their sibling-pinned OSDI adaptation."""

import itertools
import re
import shutil
import subprocess
from pathlib import Path

CORNERS = ("TT", "FF", "SS")
MODELS = tuple(
    f"{kind}_{variant}"
    for kind, variant in itertools.product(
        ("nmos", "pmos"), ("lvt", "rvt", "slvt", "sram")
    )
)

# The comparison grid. docs/verilog-a.md gives the reason for each value.
LENGTHS = ("20e-9", "21e-9")  # m: the sibling example and the card L
FINS = (1, 3)
TEMPERATURES = (25, 100)  # C: the card TNOM and a hot point
# (Vd, Vg) in volts for an n-channel card. A p-channel card reverses both signs.
CORE_BIASES = {
    "off": (0.7, 0.0),
    "subthreshold": (0.7, 0.1),
    "linear": (0.05, 0.7),
    "saturation": (0.7, 0.7),
}
# Run for every pair at REPRESENTATIVE only.
EXTRA_BIASES = {
    "accumulation": (0.7, -0.7),
    "reverse": (-0.05, 0.7),
}
REPRESENTATIVE = [("21e-9", 1, t) for t in TEMPERATURES]


def cases():
    """Every declared (corner, model, length, fins, celsius, region, vd, vg)."""
    core = itertools.product(LENGTHS, FINS, TEMPERATURES)
    points = [(*at, *bias) for at, bias in itertools.product(core, CORE_BIASES.items())]
    points += [
        (*at, *bias)
        for at, bias in itertools.product(REPRESENTATIVE, EXTRA_BIASES.items())
    ]
    for corner, model in itertools.product(CORNERS, MODELS):
        sign = 1 if model.startswith("nmos") else -1
        for length, fins, temp, region, (d, g) in points:
            yield corner, model, length, fins, temp, region, sign * d, sign * g


def check_grid(records):
    """Account for the required physical inputs of each pair, independent of run order."""
    # Index by geometry, temperature and n-channel-equivalent bias. The region
    # is a label to verify, never part of the identity of an operating point.
    required = {}
    for length, fins, temp in itertools.product(LENGTHS, FINS, TEMPERATURES):
        biases = CORE_BIASES
        if (length, fins, temp) in REPRESENTATIVE:
            biases = biases | EXTRA_BIASES
        for region, (vd, vg) in biases.items():
            required[float(length), fins, temp, vd, vg] = region

    remaining = {pair: required.copy() for pair in itertools.product(CORNERS, MODELS)}
    for corner, model, length, fins, temp, region, vd, vg in records:
        pair = (corner, model)
        sign = -1 if model.startswith("pmos") else 1
        point = (float(length), fins, temp, sign * vd, sign * vg)
        where = f"{corner} {model} L={length} NFIN={fins} {temp} C {region} Vd={vd:g} Vg={vg:g}"
        if pair not in remaining or point not in remaining[pair]:
            raise ValueError(f"{where}: repeated or unexpected ASAP7 operating point")
        expected = remaining[pair].pop(point)
        if region != expected:
            raise ValueError(f"{where}: expected region {expected} at this bias")
    for (corner, model), missing in remaining.items():
        if missing:
            point, region = next(iter(missing.items()))
            raise ValueError(
                f"{corner} {model}: missing {len(missing)} ASAP7 operating points "
                f"including {region} {point} (L, NFIN, temp, n-channel Vd and Vg)"
            )


def lock(path):
    return dict(
        line.split("=", 1)
        for line in path.read_text().splitlines()
        if line and not line.startswith("#")
    )


def checkout(path, url, revision, *paths):
    if not re.fullmatch("[0-9a-f]{40}", revision):
        raise ValueError(f"{url}: expected a full pinned commit, got {revision!r}")
    path.mkdir()
    git = ["git", "-C", path]
    subprocess.run([*git, "init", "-q"], check=True)
    subprocess.run([*git, "config", "core.autocrlf", "false"], check=True)
    subprocess.run([*git, "remote", "add", "origin", url], check=True)
    subprocess.run([*git, "sparse-checkout", "set", "--no-cone", *paths], check=True)
    subprocess.run(
        [*git, "fetch", "-q", "--depth=1", "--filter=blob:none", "origin", revision],
        check=True,
    )
    subprocess.run([*git, "checkout", "-q", "--detach", "FETCH_HEAD"], check=True)
    actual = subprocess.check_output([*git, "rev-parse", "HEAD"], text=True).strip()
    if actual != revision:
        raise ValueError(f"{path}: expected {revision}, checked out {actual}")


def prepare(work):
    """Fetch into this run's external directory. Return the original and adapted roots."""
    pin = lock(Path(__file__).with_name("ngspice.lock"))
    sibling = work / "pdks"
    checkout(
        sibling,
        f"https://github.com/{pin['PDKS_REPO']}.git",
        pin["PDKS_REF"],
        "/pdks/asap7/",
        "/ngspice/asap7/",
        "/LICENSE",
    )
    manifest = sibling / "pdks/asap7"
    upstream = lock(manifest / "upstream.lock")
    pdk = work / "asap7_pdk_r1p7"
    checkout(
        pdk,
        upstream["ASAP7_PDK_URL"],
        upstream["ASAP7_PDK_COMMIT"],
        "/models/hspice/",
        "/LICENSE",
    )
    # Includes the BSD notice. The sibling adapter checks all three outputs
    # against ngspice/asap7/adapted.sha256 before returning.
    checker = ["sha256sum"] if shutil.which("sha256sum") else ["shasum", "-a", "256"]
    subprocess.run([*checker, "-c", manifest / "models.sha256"], cwd=pdk, check=True)
    adapted = work / "adapted"
    subprocess.run(
        [sibling / "ngspice/asap7/adapt-models.sh", pdk, adapted], check=True
    )
    return pdk, adapted


def strip_version_warning(log, model):
    # ngspice prints a three-line diagnostic for the HSPICE version metadata.
    # Match the whole record so an adjacent ignored parameter still fails.
    return re.sub(
        rf"^[ \t]*Warning: Model issue on line \d+ :\s*\n[ \t]*\.model {re.escape(model)} "
        r"bsimcmg [^\n]*\n[ \t]*unrecognized parameter \(version\) - ignored[ \t]*$",
        "",
        log,
        flags=re.MULTILINE | re.IGNORECASE,
    )


def check_clean(log, label):
    if re.search(
        r"\b(warning|error|fatal|unrecognized|unknown|ignored)\b",
        log,
        re.IGNORECASE,
    ):
        raise ValueError(f"{label}: unexpected ngspice diagnostic:\n{log}")


def check_diagnostics(log, model):
    check_clean(strip_version_warning(log, model), f"ASAP7 {model}")


def check_bind_errors(work, exe, pdk, length, fins, temp):
    # Exercise the same original-card -> generated binder path, independently
    # of the manifest check. Keep the verified originals intact.
    bad = work / "invalid"
    card = Path("models/hspice/7nm_TT_160803.pm")
    (bad / card.parent).mkdir(parents=True)
    original = (pdk / card).read_text()
    for name, assignment in [
        ("UNKNOWN_SELECTOR", "unknown_selector=0"),
        ("NQSMOD", "nqsmod=1"),
    ]:
        changed, count = re.subn(
            r"\bnqsmod\s*=\s*0\b", assignment, original, flags=re.IGNORECASE
        )
        if count != 8:
            raise ValueError(f"expected NQSMOD on all eight TT cards, found {count}")
        (bad / card).write_text(changed)
        proc = subprocess.run(
            [exe, "--asap7", bad, "TT", "nmos_rvt", length, fins, temp],
            check=False,
            capture_output=True,
            text=True,
        )
        if proc.returncode == 0 or not all(
            s in proc.stderr for s in ["TT nmos_rvt", name]
        ):
            raise ValueError(
                f"expected TT nmos_rvt to reject {assignment}, got {proc.stderr!r}"
            )
