"""Regression cases for incomplete or invalid PSP matrix measurements."""

import unittest

from psp_matrix import PORTS, compare, table


class MatrixReader(unittest.TestCase):
    def setUp(self):
        off = "point -40 off 1.2 0 0"
        sub = "point -40 sub 1.2 0.3 0"
        self.deck = [f"Nnd_nom_{j} d g s b nd w=1u l=0.13u" for j in (*PORTS, "gg")]
        self.deck += ["echo " + off, "echo " + sub]
        # The two points have identical bulk currents.
        dc = [f"i(vnd_nom_d_{p}) = 1.2e-12" for p in PORTS]
        ac = [f"i(vnd_nom_{j}_{i}) = 0,0" for j in PORTS for i in PORTS]
        ac[ac.index("i(vnd_nom_g_g) = 0,0")] = "i(vnd_nom_gg_g) = 0,0"
        self.off = [off] + dc + ac
        self.sub = [sub] + dc + ac

    def rows(self):
        return list(table(self.deck, self.off + self.sub, 1e6))

    def test_missing_dc_at_consecutive_equal_currents(self):
        self.assertEqual(len(self.rows()), 2)
        self.sub.remove("i(vnd_nom_d_b) = 1.2e-12")
        with self.assertRaisesRegex(ValueError, "sub.*DC.*missing.*vnd_nom_d_b"):
            self.rows()

    def test_missing_ac_at_end_of_input(self):
        self.sub.pop()
        with self.assertRaisesRegex(ValueError, "sub.*AC.*missing"):
            self.rows()

    def test_duplicate_source_cannot_replace_another(self):
        for reading, analysis in [("1.2e-12", "DC"), ("0,0", "AC")]:
            output = self.sub.copy()
            index = output.index(f"i(vnd_nom_d_g) = {reading}")
            output[index] = f"i(vnd_nom_d_d) = {reading}"
            with self.subTest(analysis=analysis), self.assertRaisesRegex(ValueError, f"{analysis}.*repeated"):
                list(table(self.deck, self.off + output, 1e6))

    def test_nonfinite_readings(self):
        for old, new in [("1.2e-12", "nan"), ("1.2e-12", "inf"), ("0,0", "-inf,0"), ("0,0", "0,1e400")]:
            output = self.sub.copy()
            index = output.index(f"i(vnd_nom_d_d) = {old}")
            output[index] = f"i(vnd_nom_d_d) = {new}"
            with self.subTest(reading=new), self.assertRaisesRegex(ValueError, "non-finite"):
                list(table(self.deck, self.off + output, 1e6))

    def test_nonfinite_table_values_against_a_finite_table(self):
        header = ["reltol 1e-3", "floor I 1e-12", "floor G 1e-14", "floor C 1e-18"]
        good = self.rows()
        for token in ["nan", "inf"]:
            bad = [good[0].replace("-1.20000000000000e-12", token, 1), good[1]]
            for ref, got in [(good, bad), (bad, good)]:
                with self.subTest(token=token), self.assertRaisesRegex(ValueError, "non-finite"):
                    compare(header + ref, got)


if __name__ == "__main__":
    unittest.main()
