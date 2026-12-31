"""Regressions against the retained results of bsimcmg-device --check --asap7 --keep."""

import itertools
import re
import runpy
import shlex
import shutil
import subprocess
import sys
import tempfile
import unittest
from collections import defaultdict
from pathlib import Path

import asap7

driver = runpy.run_path(str(Path(__file__).with_name("bsimcmg-device")))


class Coverage(unittest.TestCase):
    def test_changed_bias_or_region_and_missing_case_fail(self):
        cases = list(asap7.cases())
        point = ("TT", "nmos_rvt", "21e-9", 1, 25, "subthreshold", 0.7, 0.1)
        index = cases.index(point)
        for replacement in [(*point[:-1], 0.0), (*point[:5], "off", *point[6:])]:
            changed = cases.copy()
            changed[index] = replacement
            with self.subTest(replacement=replacement):
                self.assertRaisesRegex(
                    ValueError,
                    "TT nmos_rvt.*(repeated|expected region)",
                    asap7.check_grid,
                    changed,
                )
        with self.assertRaisesRegex(ValueError, "TT nmos_rvt: missing.*subthreshold"):
            asap7.check_grid([*cases[:index], *cases[index + 1 :]])


class RetainedGrid(unittest.TestCase):
    work = None

    @classmethod
    def setUpClass(cls):
        if cls.work is None:
            raise unittest.SkipTest("pass the retained oracle run directory")

    def test_decks_and_measurements_cover_the_documented_grid(self):
        # Read solver inputs from disk, independent of the case generator.
        observed = defaultdict(list)
        for run in self.work.glob("grid_*"):
            circuit = (run / "deck.sp").read_text().split(".control", 1)[0]
            lines = [
                shlex.split(line)
                for line in circuit.splitlines()
                if line.strip() and not line.startswith("*")
            ]
            deck = {key: fields for key, *fields in lines}
            corner = Path(deck[".include"][0]).stem.removeprefix("7nm_")
            model, length, fins = deck["Ndut"][4:]
            sign = -1 if model.startswith("pmos") else 1
            region = run.name.rsplit("_", 1)[1]
            for port in "sb":
                self.assertEqual(float(deck["v" + port][2]), 0.0, run.name)
            observed[corner, model].append(
                (
                    float(length.removeprefix("l=")),
                    int(fins.removeprefix("nfin=")),
                    int(deck[".temp"][0]),
                    region,
                    sign * float(deck["vd"][2]),
                    sign * float(deck["vg"][2]),
                )
            )
            self.assertEqual(len(driver["port_reference"](run)), 148, run.name)

        models = [f"{p}mos_{v}" for p in "np" for v in ("lvt", "rvt", "slvt", "sram")]
        pairs = set(itertools.product(("TT", "FF", "SS"), models))
        self.assertEqual(set(observed), pairs)
        core = [
            ("off", 0.7, 0.0),
            ("subthreshold", 0.7, 0.1),
            ("linear", 0.05, 0.7),
            ("saturation", 0.7, 0.7),
        ]
        extra = [("accumulation", 0.7, -0.7), ("reverse", -0.05, 0.7)]
        required = [
            (length, fins, temp, *bias)
            for length, fins, temp, bias in itertools.product(
                (20e-9, 21e-9), (1, 3), (25, 100), core
            )
        ] + [(21e-9, 1, t, *bias) for t, bias in itertools.product((25, 100), extra)]
        for pair, observations in observed.items():
            with self.subTest(pair=pair):
                self.assertCountEqual(observations, required)

    def test_resolved_off_state_signals_cannot_be_zeroed(self):
        run = self.work / "grid_SS_nmos_sram_21e-9_1_25_off"
        reference = driver["port_reference"](run)
        stdout = subprocess.check_output(
            [
                self.work / "target/debug/bsimcmg-device",
                "--asap7",
                "--ports",
                self.work / "asap7_pdk_r1p7",
                "SS",
                "nmos_sram",
                "21e-9",
                "1",
                "25",
                "0.7",
                "0",
            ],
            text=True,
        )
        for name in ("Is", "Gsd", "Re(Ysd)@1000000Hz"):
            with self.subTest(signal=name):
                changed, count = re.subn(
                    rf"^{re.escape(name)} \S+$", f"{name} 0", stdout, flags=re.MULTILINE
                )
                self.assertEqual(count, 1)
                with self.assertRaisesRegex(
                    ValueError, rf"{run.name} {re.escape(name)}: got 0"
                ):
                    driver["compare_ports"](
                        run.name,
                        reference,
                        changed,
                        defaultdict(float),
                        asap7_grid=True,
                    )

    def test_unexpected_measurement_identifies_case_and_file(self):
        case = "grid_SS_nmos_sram_21e-9_1_25_off"
        with tempfile.TemporaryDirectory() as scratch:
            run = shutil.copytree(self.work / case, Path(scratch) / case)
            (run / "g_extra_d.txt").write_text("0 0\n")
            with self.assertRaisesRegex(
                ValueError, rf"{case}.*unexpected.*g_extra_d\.txt"
            ):
                driver["port_reference"](run)


class Inverter(unittest.TestCase):
    """The comparison's failure cases, on the retained inverter runs."""

    work = None

    def setUp(self):
        if self.work is None:
            raise unittest.SkipTest("pass the retained oracle run directory")

    def test_deck_wires_both_rvt_cards_with_the_declared_instances(self):
        for analysis in ("dc", "tran"):
            text = (self.work / f"inverter-{analysis}/deck.sp").read_text()
            lines = [line.split() for line in text.split(".control")[0].splitlines()]
            deck = {line[0]: line[1:] for line in lines if line and line[0] != "*"}
            geometry = ["l=20e-9", "nfin=3"]
            self.assertEqual(
                deck["Nmn"], ["out", "in", "0", "0", "nmos_rvt", *geometry]
            )
            self.assertEqual(
                deck["Nmp"], ["out", "in", "vdd", "vdd", "pmos_rvt", *geometry]
            )
            self.assertEqual(deck["vdd"], ["vdd", "0", "0.7"])
            self.assertEqual(deck[".temp"], ["25"])
            self.assertEqual(Path(deck[".include"][0].strip('"')).name, "7nm_TT.pm")

    def rows(self):
        names = ["Vin", "V(out)", "I(vdd)"]
        path = self.work / "inverter-dc/dc.txt"
        lines = path.read_text().splitlines()
        return driver["table"](lines, names, "dc"), lines, names

    def test_missing_nonfinite_and_wrong_values_name_the_case_and_signal(self):
        rows, lines, names = self.rows()
        checked = driver["inverter_dc_rows"](rows, "dc")
        axis = driver["INVERTER_VIN"]
        tolerances = driver["INVERTER_DC_TOL"]
        driver["compare_points"]("dc", axis, checked, checked, tolerances, {})
        with self.assertRaisesRegex(ValueError, "dc: expected 57 input points"):
            driver["inverter_dc_rows"](rows[:20] + rows[21:], "dc")
        with self.assertRaisesRegex(ValueError, "dc: expected Vin="):
            driver["inverter_dc_rows"](rows[:20] + [rows[21]] + rows[21:], "dc")
        with self.assertRaisesRegex(ValueError, r"dc V\(out\): nonfinite"):
            fields = lines[3].split()
            driver["table"]([f"{fields[0]} nan {fields[2]}"], names, "dc")
        for column, name in enumerate(tolerances):
            changed = [list(row) for row in checked]
            atol, rtol = tolerances[name]
            changed[28][column] += 10 * (atol + rtol * abs(changed[28][column]))
            with self.assertRaisesRegex(ValueError, rf"dc {re.escape(name)} at 0.35"):
                driver["compare_points"]("dc", axis, changed, checked, tolerances, {})

    def test_stuck_output_and_unbracketed_sample_fail(self):
        rows = driver["oracle_table"](
            self.work / "inverter-tran",
            "tran.txt",
            ["seconds", *driver["INVERTER_TRAN_TOL"]],
        )
        driver["check_switches"]("tran", rows)
        stuck = [[row[0], row[1], 0.7, *row[3:]] for row in rows]
        with self.assertRaisesRegex(ValueError, "tran: V.out. does not switch"):
            driver["check_switches"]("tran", stuck)
        short = [row for row in rows if row[0] < 100e-12]
        with self.assertRaisesRegex(ValueError, "tran: missing samples bracketing"):
            list(
                driver["sample"](
                    short,
                    driver["INVERTER_TIMES"],
                    "tran",
                    driver["INVERTER_STEP"],
                )
            )


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(f"usage: {sys.argv[0]} KEPT_DIRECTORY")
    RetainedGrid.work = Path(sys.argv.pop()).resolve(strict=True)
    Inverter.work = RetainedGrid.work
    unittest.main()
