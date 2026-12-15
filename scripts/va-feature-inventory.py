#!/usr/bin/env python3
"""Count the Verilog-AMS language features used by a set of Verilog-A files.

Usage:
    va-feature-inventory.py NAME=path [NAME=path ...] [--files]

Each NAME=path names one model: the path is a directory (every *.va, *.vams,
*.include, *.vam and *.h file below it is read) or a single file. Comments are
stripped before matching, so a feature named only in a comment does not count.
The output is one tab-separated row per model with a count per feature; the
feature columns are printed in the header row. Counts come from regular
expressions, so they are an inventory of what is present, not a parse.
"""
import os
import re
import sys

FEATURES = [
    ("preprocessor", "`include", r"`include\b"),
    ("preprocessor", "`define", r"`define\b"),
    ("preprocessor", "`undef", r"`undef\b"),
    ("preprocessor", "`ifdef/`ifndef/`else/`endif", r"`(?:ifdef|ifndef|else|elsif|endif)\b"),
    ("preprocessor", "macro call", r"`(?!include|define|undef|ifdef|ifndef|else|elsif|endif|__FILE__|__LINE__)[A-Za-z_]\w*"),
    ("preprocessor", "macro line continuation", r"\\\n"),
    ("structure", "module", r"\bmodule\b"),
    ("structure", "inout", r"\binout\b"),
    ("structure", "input", r"\binput\b"),
    ("structure", "output", r"\boutput\b"),
    ("structure", "electrical", r"\belectrical\b"),
    ("structure", "discipline decl", r"\bdiscipline\s+\w+\s*;"),
    ("structure", "nature decl", r"\bnature\s+\w+\s*;"),
    ("structure", "branch", r"\bbranch\b"),
    ("structure", "port array", r"\b(?:electrical|inout|input|output)\s+\w+\s*\["),
    ("parameters", "parameter", r"\bparameter\b"),
    ("parameters", "localparam", r"\blocalparam\b"),
    ("parameters", "range from", r"\bfrom\s*[\(\[]"),
    ("parameters", "range inf", r"\bfrom\s*[\(\[][^\)\]]*\binf\b"),
    ("parameters", "attribute (* *)", r"\(\*[^\)]*\*\)"),
    ("parameters", "string type", r"\b(?:parameter\s+)?string\b"),
    ("parameters", "integer type", r"\binteger\b"),
    ("parameters", "genvar", r"\bgenvar\b"),
    ("parameters", "real type", r"\breal\b"),
    ("parameters", "array decl", r"\b(?:real|integer)\s+\w+\s*\["),
    ("analog", "analog block", r"\banalog\b"),
    ("analog", "named block", r"\bbegin\s*:\s*\w+|\bend\s*:\s*\w+"),
    ("analog", "contribution <+", r"<\+"),
    ("analog", "V()", r"(?<![\w$])V\s*\("),
    ("analog", "I()", r"(?<![\w$])I\s*\("),
    ("analog", "@(initial_model)", r"@\s*\(\s*initial_model\b"),
    ("analog", "@(initial_instance)", r"@\s*\(\s*initial_instance\b"),
    ("analog", "@(initial_step)", r"@\s*\(\s*initial_step\b"),
    ("analog", "@(final_step)", r"@\s*\(\s*final_step\b"),
    ("analog", "@(timer)", r"@\s*\(\s*timer\b"),
    ("analog", "@(cross/above/edge)", r"@\s*\(\s*(?:cross|above|posedge|negedge)\b"),
    ("analog", "ddt", r"(?<![\w$.])ddt\s*\("),
    ("analog", "idt", r"(?<![\w$.])idt\s*\("),
    ("analog", "absdelay", r"\babsdelay\s*\("),
    ("analog", "transition", r"\btransition\s*\("),
    ("analog", "slew", r"\bslew\s*\("),
    ("analog", "limexp", r"\blimexp\s*\("),
    ("analog", "pow", r"(?<![\w$.])pow\s*\("),
    ("analog", "exp", r"(?<![\w$.])exp\s*\("),
    ("analog", "ln/log", r"(?<![\w$.])(?:ln|log|log10)\s*\("),
    ("analog", "sqrt", r"(?<![\w$.])sqrt\s*\("),
    ("analog", "min/max", r"(?<![\w$.])(?:min|max)\s*\("),
    ("analog", "abs", r"(?<![\w$.])abs\s*\("),
    ("analog", "floor/ceil", r"(?<![\w$.])(?:floor|ceil)\s*\("),
    ("analog", "trig", r"(?<![\w$.])(?:sin|cos|tan|asin|acos|atan|atan2|sinh|cosh|tanh)\s*\("),
    ("analog", "$temperature", r"\$temperature\b"),
    ("analog", "$mfactor", r"\$mfactor\b"),
    ("analog", "$vt", r"\$vt\b"),
    ("analog", "$limit", r"\$limit\b"),
    ("analog", "$simparam/$param_given/$port_connected", r"\$(?:simparam|param_given|port_connected)\b"),
    ("analog", "$strobe/$display/$warning/$error/$finish", r"\$(?:strobe|display|warning|error|finish)\b"),
    ("analog", "white_noise", r"\bwhite_noise\s*\("),
    ("analog", "flicker_noise", r"\bflicker_noise\s*\("),
    ("analog", "inf literal", r"(?<![\w.])inf(?![\w])"),
    ("control", "if", r"\bif\b"),
    ("control", "else if", r"\belse\s+if\b"),
    ("control", "case", r"\bcase\b"),
    ("control", "for", r"\bfor\s*\("),
    ("control", "while", r"\bwhile\s*\("),
    ("control", "generate", r"\bgenerate\b"),
    ("control", "?: operator", r"\?"),
    ("control", "analog function", r"\banalog\s+function\b"),
]


def strip_comments(text):
    out = []
    i = 0
    n = len(text)
    while i < n:
        c = text[i]
        if c == "/" and i + 1 < n and text[i + 1] == "/":
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif c == "/" and i + 1 < n and text[i + 1] == "*":
            j = text.find("*/", i + 2)
            j = n - 2 if j < 0 else j
            out.append("\n" * text.count("\n", i, j + 2))
            i = j + 2
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1])
            i = j + 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def collect_files(target):
    if os.path.isfile(target):
        return [target]
    files = []
    for root, _dirs, names in os.walk(target):
        for name in sorted(names):
            if name.endswith((".va", ".vams", ".include", ".vam", ".h")):
                files.append(os.path.join(root, name))
    return sorted(files)


def inventory(files):
    text = "\n".join(open(f, encoding="utf-8", errors="replace").read() for f in files)
    stripped = strip_comments(text)
    counts = [len(re.findall(rx, stripped, flags=re.S)) for _group, _feat, rx in FEATURES]
    return files, stripped.count("\n") + 1, len(text.encode("utf-8")), counts


def main(argv):
    targets = []
    list_files = "--files" in argv
    for arg in argv[1:]:
        if arg.startswith("--"):
            continue
        name, sep, path = arg.partition("=")
        if not sep or not path:
            raise SystemExit(f"bad argument {arg!r}: expected NAME=path")
        targets.append((name, path))
    print("\t".join(["model", "files", "lines", "bytes"] + [feat for _g, feat, _rx in FEATURES]))
    for name, path in targets:
        files, lines, nbytes, counts = inventory(collect_files(path))
        print("\t".join([name, str(len(files)), str(lines), str(nbytes)] + [str(c) for c in counts]))
        if list_files:
            for f in files:
                print(f"# {f}", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv)
