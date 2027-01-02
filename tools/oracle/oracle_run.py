"""The scratch-directory run that the oracle commands share."""

import os
import shutil
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent


def output(*cmd, **kwargs):
    return subprocess.check_output(cmd, text=True, **kwargs).strip()


def run(parser, args, name, measure):
    """Run `measure` in a new directory outside the repository."""
    cache = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache"))
    home = Path(
        os.environ.get("CAPSAICIN_ORACLE_HOME", cache / "capsaicin/oracle")
    ).resolve()
    common = Path(
        output(
            "git", "-C", ROOT, "rev-parse", "--path-format=absolute", "--git-common-dir"
        )
    )
    if home.is_relative_to(ROOT) or (
        common.name == ".git" and home.is_relative_to(common.parent)
    ):
        parser.error("set CAPSAICIN_ORACLE_HOME outside the repository")
    os.environ["CAPSAICIN_ORACLE_HOME"] = str(home)
    os.environ.setdefault("CARGO_TARGET_DIR", str(ROOT / "target"))
    os.environ["CARGO_TARGET_DIR"] = str(Path(os.environ["CARGO_TARGET_DIR"]).resolve())
    home.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix=name + ".", dir=home))
    try:
        measure(work, args)
    finally:
        if args.keep:
            print(f"Kept {work}", flush=True)
        else:
            shutil.rmtree(work)
