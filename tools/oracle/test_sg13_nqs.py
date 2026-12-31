"""Regression tests for the SG13G2 NQS wrong-model controls."""

from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
import runpy
import unittest


ORACLE = runpy.run_path(str(Path(__file__).with_name("sg13-nqs")))
WRAPPER = "sg13_lv_nmos"
SAMPLE = ("Re", "d,s", 0)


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


if __name__ == "__main__":
    unittest.main()
