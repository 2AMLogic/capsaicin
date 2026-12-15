#!/usr/bin/env python3
"""Tabulate the BSIM4 versions and selector values that SPICE model cards declare.

Scans library directories for ``.model`` cards at BSIM4 levels and prints the
distinct selector tuples as Markdown. ``--check`` compares that output with the
generated section of a document, so a committed table can be reproduced from a
pinned checkout.
"""
import argparse
import difflib
import glob
import os
import re
import sys
from collections import OrderedDict, defaultdict

SELECTORS = [
    "version", "binunit", "paramchk", "mobmod", "mtrlmod", "rdsmod", "igcmod",
    "igbmod", "cvchargemod", "capmod", "rgatemod", "rbodymod", "trnqsmod",
    "acnqsmod", "fnoimod", "tnoimod", "diomod", "tempmod", "permod", "geomod",
    "rgeomod", "wpemod",
]
BSIM4_LEVELS = {"14", "54"}
NON_LIBRARY_DIRS = {"tests", "testing"}
UNSET = "\u2013"
SECTION_START = "<!-- bsim4-selectors:start -->"
SECTION_END = "<!-- bsim4-selectors:end -->"
NAME_VALUE = re.compile(r"([A-Za-z_][A-Za-z0-9_]*)\s*=\s*([^,\s]+)")


def strip_comment(line):
    for position, character in enumerate(line):
        if character in "$;":
            return line[:position]
    return line


def statements(text):
    current = None
    for raw in text.splitlines():
        stripped = strip_comment(raw).strip()
        if not stripped or stripped.startswith("*"):
            continue
        if stripped.startswith("+"):
            if current is not None:
                current.append(stripped[1:])
            continue
        if current is not None:
            yield current
        current = [stripped]
    if current is not None:
        yield current


def parse_models(text):
    for lines in statements(text):
        tokens = " ".join(lines).split()
        if len(tokens) < 3 or tokens[0].lower() != ".model":
            continue
        params = OrderedDict(
            (match.group(1).lower(), match.group(2))
            for match in NAME_VALUE.finditer(" ".join(tokens[3:]))
        )
        yield tokens[1], tokens[2].lower(), params


def normalise(value):
    try:
        number = float(value)
    except ValueError:
        return value
    return str(int(number)) if number == int(number) else repr(number)


def device_stem(model_name):
    return re.sub(r"\.\d+$", "", model_name)


def library_files(roots):
    for root in roots:
        for path in sorted(glob.glob(os.path.join(root, "**", "*.spice"), recursive=True)):
            parts = set(os.path.relpath(path, root).split(os.sep)[:-1])
            if not parts & NON_LIBRARY_DIRS:
                yield path


def scan(pdk, roots):
    cards = []
    for path in library_files(roots):
        with open(path, errors="replace") as handle:
            for name, kind, params in parse_models(handle.read()):
                if normalise(params.get("level", "")) not in BSIM4_LEVELS:
                    continue
                selectors = tuple(
                    normalise(params[selector]) if selector in params else None
                    for selector in SELECTORS
                )
                flags = sorted(
                    key for key in params
                    if key.endswith("mod") and key not in SELECTORS
                )
                cards.append((device_stem(name), kind, selectors, path, flags))
    return cards


def render(pdk, cards):
    lines = []
    versions = defaultdict(lambda: [0, set()])
    for stem, _kind, selectors, _path, _flags in cards:
        version = selectors[0] or UNSET
        versions[version][0] += 1
        versions[version][1].add(stem)
    lines += ["| PDK | `version` | Cards | Devices |", "|---|---|---|---|"]
    for version, (count, stems) in sorted(versions.items(), key=lambda item: (-item[1][0], item[0])):
        lines.append("| %s | %s | %d | %d |" % (pdk, version, count, len(stems)))
    lines.append("")
    groups = defaultdict(lambda: [0, set(), set()])
    for stem, _kind, selectors, path, _flags in cards:
        entry = groups[selectors]
        entry[0] += 1
        entry[1].add(stem)
        entry[2].add(os.path.basename(path))
    ordered = sorted(
        groups.items(),
        key=lambda item: (-item[1][0], tuple(value or "" for value in item[0])),
    )
    ids = {selectors: "%s-%d" % (pdk, number) for number, (selectors, _) in enumerate(ordered, 1)}
    header = ["Id", "PDK"] + ["`%s`" % selector for selector in SELECTORS] + ["Cards", "Devices", "Files"]
    lines += ["| " + " | ".join(header) + " |", "|" + "---|" * len(header)]
    for selectors, (count, stems, files) in ordered:
        cells = [ids[selectors], pdk] + [value or UNSET for value in selectors]
        lines.append("| " + " | ".join(cells) + " | %d | %d | %d |" % (count, len(stems), len(files)))
    lines.append("")
    lines += ["| PDK | Device | Type | Selectors | Cards | Files |", "|---|---|---|---|---|---|"]
    devices = defaultdict(lambda: [None, 0, set()])
    for stem, kind, selectors, path, _flags in cards:
        entry = devices[(stem, kind, selectors)]
        entry[0] = kind
        entry[1] += 1
        entry[2].add(os.path.basename(path))
    for (stem, kind, selectors), (_, count, files) in sorted(devices.items(), key=lambda item: (item[0][1], item[0][0])):
        lines.append("| %s | %s | %s | %s | %d | %d |" % (pdk, stem, kind, ids[selectors], count, len(files)))
    lines.append("")
    unlisted = sorted({flag for card in cards for flag in card[4]})
    lines.append("Unlisted `*mod` parameters on these cards: %s." % (", ".join(unlisted) if unlisted else "none"))
    return lines


def build(pdks):
    lines = ["### Declared `version` values and selector values", ""]
    for pdk, _roots in pdks:
        lines += ["#### " + pdk, ""]
        lines += render(pdk, scan(pdk, _roots))
        lines.append("")
    while lines and lines[-1] == "":
        lines.pop()
    return "\n".join(lines) + "\n"


def parse_pdk(value):
    name, separator, roots = value.partition("=")
    if not separator or not name or not roots:
        raise argparse.ArgumentTypeError("expected NAME=DIR[,DIR...], got %r" % value)
    return name, roots.split(",")


def section(document):
    text = open(document, encoding="utf-8").read()
    if SECTION_START not in text or SECTION_END not in text:
        raise SystemExit("%s: missing %s / %s markers" % (document, SECTION_START, SECTION_END))
    return text.split(SECTION_START, 1)[1].split(SECTION_END, 1)[0].strip("\n")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.strip().splitlines()[0])
    parser.add_argument("--pdk", action="append", type=parse_pdk, default=[], metavar="NAME=DIR[,DIR...]")
    parser.add_argument("--check", metavar="DOC", help="compare with the generated section of DOC")
    args = parser.parse_args(argv)
    if not args.pdk:
        parser.error("--pdk is required")
    generated = build(args.pdk)
    if args.check:
        committed = section(args.check)
        if generated.rstrip("\n") == committed.rstrip("\n"):
            print("%s: generated section is up to date" % args.check)
            return 0
        sys.stdout.writelines(
            difflib.unified_diff(
                (committed.rstrip("\n") + "\n").splitlines(keepends=True),
                generated.splitlines(keepends=True),
                fromfile=args.check,
                tofile="model cards",
            )
        )
        return 1
    sys.stdout.write(generated)
    return 0


if __name__ == "__main__":
    sys.exit(main())
