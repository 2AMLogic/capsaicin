"""Provide the original ASAP7 r1p7 cards and their sibling-pinned OSDI adaptation."""

import re
import shutil
import subprocess
from pathlib import Path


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


def check_diagnostics(log, model):
    # ngspice prints a three-line diagnostic for the HSPICE version metadata.
    # Match the whole record so an adjacent ignored parameter still fails.
    remaining = re.sub(
        rf"^[ \t]*Warning: Model issue on line \d+ :\s*\n[ \t]*\.model {re.escape(model)} "
        r"bsimcmg [^\n]*\n[ \t]*unrecognized parameter \(version\) - ignored[ \t]*$",
        "",
        log,
        flags=re.MULTILINE | re.IGNORECASE,
    )
    if re.search(
        r"\b(warning|error|fatal|unrecognized|unknown|ignored)\b",
        remaining,
        re.IGNORECASE,
    ):
        raise ValueError(f"ASAP7 {model}: unexpected ngspice diagnostic:\n{log}")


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
