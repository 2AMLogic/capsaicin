"""Regression tests for the SG13G2 NQS wrong-model controls and the checks of
ngspice's listings that sg13-nqs shares with sg13-mos."""

from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import runpy
import unittest


ORACLE = runpy.run_path(str(Path(__file__).with_name("sg13-nqs")))
WRAPPER = "sg13_lv_nmos"
SAMPLE = ("Re", "d,s", 0)
MOS = ORACLE["sg13_mos"]
LINE = "n.x1.n1 d g s b x1:card w = 1e-06 l=1.3e-07"
LISTING = f"     1 : vd d 0 1\n     2 : {LINE}\n     3 : .end\n"
DEVHELP = """Model Parameters
 id# Name Dir Description
   1 type in channel type
Instance Parameters
 id# Name Dir Description
   1 W inout width
   2 L in length
   3 m in multiplier
   4 _mfactor inout multiplier
   5 ids out current
"""


class WrongModelControls(unittest.TestCase):
    def setUp(self):
        self.reference = {0: dict.fromkeys(ORACLE["expected_keys"](WRAPPER), 0.0)}
        self.controls = (
            (ORACLE["quasi_static_is_seen"], "within the tolerance"),
            (ORACLE["swnqs_is_seen"], "passes with SWNQS=0"),
        )

    def test_nonfinite_samples_in_either_response_fail(self):
        for control, _ in self.controls:
            for value in (float("nan"), float("inf"), -float("inf")):
                invalid = {0: {**self.reference[0], SAMPLE: value}}
                for got, want in ((invalid, self.reference), (self.reference, invalid)):
                    with self.subTest(
                        control=control.__name__, got_invalid=got is invalid, value=value
                    ):
                        with self.assertRaisesRegex(ValueError, r"non-finite.*Re Y\[d,s\]"):
                            control(WRAPPER, got, want)

    def test_finite_difference_has_to_exceed_tolerance(self):
        for control, message in self.controls:
            with self.subTest(control=control.__name__):
                close = {0: {**self.reference[0], SAMPLE: 5e-16}}
                with self.assertRaisesRegex(ValueError, message):
                    control(WRAPPER, close, self.reference)
                different = {0: {**self.reference[0], SAMPLE: 1e-12}}
                with redirect_stdout(StringIO()) as out:
                    control(WRAPPER, different, self.reference)
                self.assertIn("tolerances", out.getvalue())


class ExpandedLine(unittest.TestCase):
    def check(self, listing):
        ours = {
            "mos": "n.x1.n1",
            "model": "x1:card",
            "ports": ["d", "g", "s", "b"],
            "line": {"w": 1e-6, "l": 1.3e-7, "m": 2.0},
        }
        return MOS.line_arguments(WRAPPER, listing, ours)

    def test_agreeing_line_returns_arguments_without_multiplier(self):
        self.assertEqual(self.check(LISTING), {"w": 1e-6, "l": 1.3e-7})
        # Inside the relative tolerance of 1e-12.
        self.check(LISTING.replace("1e-06", "1.0000000000001e-06"))

    def test_line_has_to_appear_once(self):
        for listing in ("     1 : vd d 0 1\n", LISTING + f"     4 : {LINE}\n"):
            with self.subTest(listing=listing), self.assertRaises(ValueError):
                self.check(listing)

    def test_changed_line_fails(self):
        for old, new, message in (
            ("d g s b", "s g d b", r"nodes \['s', 'g', 'd', 'b'\]"),
            ("x1:card", "x1:other", "ngspice selects x1:other, not x1:card"),
            (" l=1.3e-07", "", "instance arguments"),
            (" l=1.3e-07", " l=1.3e-07 ng=2", "instance arguments"),
            ("1e-06", "1.00000000001e-06", "instance w = 1e-06, ngspice"),
            ("1e-06", "nan", "instance w = 1e-06, ngspice nan"),
        ):
            with self.subTest(new=new), self.assertRaisesRegex(ValueError, message):
                self.check(LISTING.replace(old, new))


class DevhelpInputs(unittest.TestCase):
    def test_agreeing_inputs_are_counted(self):
        self.assertEqual(MOS.devhelp_parameters(DEVHELP, ["w", "l"]), 2)

    def test_changed_inputs_fail(self):
        for text, name in (
            (DEVHELP.replace("   2 L in length\n", ""), "l"),
            (DEVHELP + "   6 ng in fingers\n", "ng"),
            (DEVHELP.replace("ids out", "ids in"), "ids"),
        ):
            with self.subTest(name=name), self.assertRaisesRegex(
                ValueError, rf"instance parameters differ: \['{name}'\]"
            ):
                MOS.devhelp_parameters(text, ["w", "l"])

    def test_instance_section_has_to_appear_once(self):
        for text in (DEVHELP.replace("Instance Parameters", ""), DEVHELP * 2):
            with self.subTest(text=text), self.assertRaises(ValueError):
                MOS.devhelp_parameters(text, ["w", "l"])


if __name__ == "__main__":
    unittest.main()
