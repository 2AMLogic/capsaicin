import contextlib
import io
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bsim4_selectors  # noqa: E402

TWO_BIN_CARD = """\
* a two-bin nmos card written for this test
.subckt dev_a d g s b
m1 d g s b dev_a__model w=1 l=0.1
.model dev_a__model.0 nmos
+ level = 54.0
+ version = 4.5
+ binunit = 2.0 $ trailing comment
+ mobmod = 0
.model dev_a__model.1 nmos level=54 version=4.5 binunit=2 mobmod=0
"""

OTHER_CARDS = """\
.model dev_b.0 pmos level=14 version=4.6 binunit=1 geomod=1 ; inline comment
.model dev_c.0 pmos level=54 version=4.6 binunit=1 geomod=1 toxmod=3
.model not_bsim4.0 nmos level=8 version=1
"""

TEST_DECK = """\
.model in_a_test_dir.0 nmos level=54 version=4.5
"""


class Library:
    def __init__(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = os.path.join(self.directory.name, "lib")
        os.makedirs(os.path.join(self.root, "tests"))
        self.write("a.spice", TWO_BIN_CARD)
        self.write("b.spice", OTHER_CARDS)
        self.write(os.path.join("tests", "t.spice"), TEST_DECK)

    def write(self, relative, text):
        with open(os.path.join(self.root, relative), "w", encoding="utf-8") as handle:
            handle.write(text)

    def close(self):
        self.directory.cleanup()


class ExtractorTest(unittest.TestCase):
    def setUp(self):
        self.library = Library()
        self.addCleanup(self.library.close)

    def run_main(self, argv):
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            status = bsim4_selectors.main(argv)
        return status, stdout.getvalue(), stderr.getvalue()

    def test_statements_join_continuations_and_drop_comments(self):
        statements = list(bsim4_selectors.statements(TWO_BIN_CARD))
        self.assertEqual(len(statements), 4)
        self.assertEqual(" ".join(statements[2]).split()[:4], [".model", "dev_a__model.0", "nmos", "level"])
        models = {name: params for name, _kind, params in bsim4_selectors.parse_models(TWO_BIN_CARD)}
        self.assertEqual(models["dev_a__model.0"]["mobmod"], "0")
        self.assertNotIn("trailing", " ".join(models["dev_a__model.0"]))

    def test_parse_models_reads_selectors_and_ignores_inline_comments(self):
        models = {name: params for name, _kind, params in bsim4_selectors.parse_models(OTHER_CARDS)}
        self.assertEqual(set(models), {"dev_b.0", "dev_c.0", "not_bsim4.0"})
        self.assertEqual(models["dev_b.0"]["geomod"], "1")
        self.assertNotIn("inline", models["dev_b.0"])

    def test_normalise_turns_integral_floats_into_integers(self):
        self.assertEqual(bsim4_selectors.normalise("54.0"), "54")
        self.assertEqual(bsim4_selectors.normalise("4.5"), "4.5")
        self.assertEqual(bsim4_selectors.normalise("4.62"), "4.62")

    def test_scan_keeps_bsim4_levels_and_skips_test_directories(self):
        cards = bsim4_selectors.scan("pdk", [self.library.root])
        names = sorted(stem for stem, _kind, _selectors, _path, _flags in cards)
        self.assertEqual(names, ["dev_a__model", "dev_a__model", "dev_b", "dev_c"])
        flags = {flag for card in cards for flag in card[4]}
        self.assertEqual(flags, {"toxmod"})

    def test_unset_selectors_are_reported_as_unset(self):
        cards = bsim4_selectors.scan("pdk", [self.library.root])
        by_name = {stem: selectors for stem, _kind, selectors, _path, _flags in cards}
        self.assertIsNone(by_name["dev_c"][bsim4_selectors.SELECTORS.index("mtrlmod")])
        self.assertEqual(by_name["dev_c"][bsim4_selectors.SELECTORS.index("geomod")], "1")

    def test_render_groups_devices_by_selector_tuple(self):
        text = "\n".join(bsim4_selectors.render("pdk", bsim4_selectors.scan("pdk", [self.library.root])))
        rows = [line for line in text.splitlines() if line.startswith("| pdk |")]
        self.assertEqual(len(rows), 5)
        self.assertIn("| pdk-1 | pdk | 4.5 | 2 | " + bsim4_selectors.UNSET + " | 0 |", text)
        self.assertIn("| pdk | dev_a__model | nmos | pdk-1 | 2 | 1 |", text)
        self.assertIn("Unlisted `*mod` parameters on these cards: toxmod.", text)

    def test_check_mode_passes_on_a_fresh_section_and_fails_on_drift(self):
        generated = bsim4_selectors.build([("pdk", [self.library.root])])
        markers = "%s\n%s\n%s\n" % (bsim4_selectors.SECTION_START, generated, bsim4_selectors.SECTION_END)
        document = os.path.join(self.library.directory.name, "doc.md")
        argv = ["--pdk", "pdk=" + self.library.root, "--check", document]
        self.library.write(os.path.join("..", "doc.md"), markers)
        status, stdout, _stderr = self.run_main(argv)
        self.assertEqual(status, 0)
        self.assertIn("up to date", stdout)
        self.library.write(os.path.join("..", "doc.md"), markers.replace("| 2 |", "| 9 |"))
        status, stdout, _stderr = self.run_main(argv)
        self.assertEqual(status, 1)
        self.assertIn("-| pdk | 4.5 | 9 |", stdout)
        self.assertIn("+| pdk | 4.5 | 2 |", stdout)


if __name__ == "__main__":
    unittest.main()
