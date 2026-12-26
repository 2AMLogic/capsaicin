//! Stamps: the slots one instance writes to, and the kernels that write
//! values through them.
//!
//! A stamp record holds, for one element, the slot of every matrix entry
//! and the unknown of every right-hand-side entry that element writes. The
//! records are computed once per circuit, when it is assembled. A kernel
//! then takes a whole array of instances and a whole array of values, one
//! per instance, and writes them all in one call: the shape a
//! struct-of-arrays device block produces its values in. A single element
//! is an array of length one.
//!
//! Every kernel allocates nothing and works for real and complex values
//! alike. The table of what each stamp writes is in `docs/mna.md`.

use super::pattern::{Matrix, Pattern};
use super::scalar::{Scalar, StampValue};

/// A two-terminal element stamped as an admittance `y` between `p` and `m`:
/// `A[p][p] += y`, `A[p][m] -= y`, `A[m][p] -= y`, `A[m][m] += y`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdmittanceSlots {
    pub pp: u32,
    pub pm: u32,
    pub mp: u32,
    pub mm: u32,
}

impl AdmittanceSlots {
    /// The `(row, col)` pairs of the stamp, in the order of the fields.
    pub fn entries(p: u32, m: u32) -> [(u32, u32); 4] {
        [(p, p), (p, m), (m, p), (m, m)]
    }

    /// The slots of an element between the unknowns `p` and `m`, where
    /// [`NO_SLOT`] is the ground node.
    pub fn new(pattern: &Pattern, p: u32, m: u32) -> Self {
        let [pp, pm, mp, mm] =
            Self::entries(p, m).map(|(row, col)| pattern.slot_or_ground(row, col));
        Self { pp, pm, mp, mm }
    }

    /// Stamps one admittance.
    pub fn stamp<T: Scalar>(self, y: T, m: &mut Matrix<T>) {
        self.write_matrix(y, m);
    }

    pub(crate) fn write_matrix<T: StampValue>(self, y: T, m: &mut Matrix<T>) {
        m.add(self.pp, y.clone());
        m.add(self.pm, -y.clone());
        m.add(self.mp, -y.clone());
        m.add(self.mm, y);
    }
}

/// A current `i` flowing from `p` to `m` through the element:
/// `b[p] -= i`, `b[m] += i`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentSlots {
    pub p: u32,
    pub m: u32,
}

impl CurrentSlots {
    /// The slots of a current between the unknowns `p` and `m`.
    pub fn new(p: u32, m: u32) -> Self {
        Self { p, m }
    }

    /// Stamps one current.
    pub fn stamp<T: Scalar>(self, i: T, m: &mut Matrix<T>) {
        m.add_rhs(self.p, -i);
        m.add_rhs(self.m, i);
    }
}

/// A branch: an element whose current `i`, flowing from `p` to `m`, is an
/// unknown, with the equation `v(p) - v(m) = value` in row `b`:
/// `A[p][b] += 1`, `A[m][b] -= 1`, `A[b][p] += 1`, `A[b][m] -= 1`,
/// `b[b] += value`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BranchSlots {
    pub pb: u32,
    pub mb: u32,
    pub bp: u32,
    pub bm: u32,
    /// The unknown of the branch equation's row, in the right-hand side.
    pub rhs: u32,
}

impl BranchSlots {
    /// The `(row, col)` pairs of the matrix part, in the order of the fields.
    pub fn entries(p: u32, m: u32, b: u32) -> [(u32, u32); 4] {
        [(p, b), (m, b), (b, p), (b, m)]
    }

    /// The slots of a branch between the unknowns `p` and `m` whose current
    /// is the unknown `b`.
    pub fn new(pattern: &Pattern, p: u32, m: u32, b: u32) -> Self {
        let [pb, mb, bp, bm] =
            Self::entries(p, m, b).map(|(row, col)| pattern.slot_or_ground(row, col));
        Self {
            pb,
            mb,
            bp,
            bm,
            rhs: b,
        }
    }

    /// Stamps the branch of a source that holds `value`.
    pub fn stamp<T: Scalar>(self, value: T, m: &mut Matrix<T>) {
        self.write_matrix(m);
        m.add_rhs(self.rhs, value);
    }

    pub(crate) fn write_matrix<T: StampValue>(self, m: &mut Matrix<T>) {
        m.add(self.pb, T::one());
        m.add(self.mb, -T::one());
        m.add(self.bp, T::one());
        m.add(self.bm, -T::one());
    }
}

/// An inductor: a branch whose equation is `v(p) - v(m) - impedance * i =
/// rhs`. The branch rows of [`BranchSlots`] are written, then
/// `A[b][b] -= impedance` and `b[b] += rhs`.
///
/// `impedance` is the coefficient of `di/dt` in the branch equation: zero
/// at DC, where the inductor is a short circuit; `j omega L` in the AC
/// analysis; the companion-model coefficient in a transient analysis. `rhs`
/// is the history term of that model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InductorSlots {
    pub branch: BranchSlots,
    /// The slot of `A[b][b]`.
    pub impedance: u32,
}

impl InductorSlots {
    /// The `(row, col)` pairs of the stamp.
    pub fn entries(p: u32, m: u32, b: u32) -> [(u32, u32); 5] {
        [(p, b), (m, b), (b, p), (b, m), (b, b)]
    }

    /// The slots of an inductor branch with the unknown `b`.
    pub fn new(pattern: &Pattern, p: u32, m: u32, b: u32) -> Self {
        Self {
            branch: BranchSlots::new(pattern, p, m, b),
            impedance: pattern.slot_or_ground(b, b),
        }
    }

    /// Stamps one inductor.
    pub fn stamp<T: Scalar>(self, impedance: T, rhs: T, m: &mut Matrix<T>) {
        self.branch.stamp(rhs, m);
        m.add(self.impedance, -impedance);
    }
}

/// A voltage-controlled voltage source: a branch holding
/// `v(p) - v(m) = gain * (v(cp) - v(cm))`. The branch rows are written,
/// then `A[b][cp] -= gain` and `A[b][cm] += gain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VcvsSlots {
    pub branch: BranchSlots,
    pub cp: u32,
    pub cm: u32,
}

impl VcvsSlots {
    /// The `(row, col)` pairs of the stamp.
    pub fn entries(p: u32, m: u32, cp: u32, cm: u32, b: u32) -> [(u32, u32); 6] {
        [(p, b), (m, b), (b, p), (b, m), (b, cp), (b, cm)]
    }

    /// The slots of a source between `p` and `m`, sensing `cp` and `cm`,
    /// with the branch unknown `b`.
    pub fn new(pattern: &Pattern, p: u32, m: u32, cp: u32, cm: u32, b: u32) -> Self {
        let [_, _, _, _, cp_slot, cm_slot] =
            Self::entries(p, m, cp, cm, b).map(|(row, col)| pattern.slot_or_ground(row, col));
        Self {
            branch: BranchSlots::new(pattern, p, m, b),
            cp: cp_slot,
            cm: cm_slot,
        }
    }

    /// Stamps one source.
    pub fn stamp<T: Scalar>(self, gain: T, m: &mut Matrix<T>) {
        self.write_matrix(gain, m);
        m.add_rhs(self.branch.rhs, T::ZERO);
    }

    pub(crate) fn write_matrix<T: StampValue>(self, gain: T, m: &mut Matrix<T>) {
        self.branch.write_matrix(m);
        m.add(self.cp, -gain.clone());
        m.add(self.cm, gain);
    }
}

/// A voltage-controlled current source: the current from `p` to `m` is
/// `gain * (v(cp) - v(cm))`. It leaves node `p` and enters node `m`:
/// `A[p][cp] += gain`, `A[p][cm] -= gain`, `A[m][cp] -= gain`,
/// `A[m][cm] += gain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VccsSlots {
    pub pcp: u32,
    pub pcm: u32,
    pub mcp: u32,
    pub mcm: u32,
}

impl VccsSlots {
    /// The `(row, col)` pairs of the stamp, in the order of the fields.
    pub fn entries(p: u32, m: u32, cp: u32, cm: u32) -> [(u32, u32); 4] {
        [(p, cp), (p, cm), (m, cp), (m, cm)]
    }

    /// The slots of a source between `p` and `m`, sensing `cp` and `cm`.
    pub fn new(pattern: &Pattern, p: u32, m: u32, cp: u32, cm: u32) -> Self {
        let [pcp, pcm, mcp, mcm] =
            Self::entries(p, m, cp, cm).map(|(row, col)| pattern.slot_or_ground(row, col));
        Self { pcp, pcm, mcp, mcm }
    }

    /// Stamps one source.
    pub fn stamp<T: Scalar>(self, gain: T, m: &mut Matrix<T>) {
        self.write_matrix(gain, m);
    }

    pub(crate) fn write_matrix<T: StampValue>(self, gain: T, m: &mut Matrix<T>) {
        m.add(self.pcp, gain.clone());
        m.add(self.pcm, -gain.clone());
        m.add(self.mcp, -gain.clone());
        m.add(self.mcm, gain);
    }
}

/// A current-controlled voltage source: a branch holding
/// `v(p) - v(m) = gain * i(s)`. The branch rows are written, then
/// `A[b][s] -= gain`, where `s` is the sensing branch's unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CcvsSlots {
    pub branch: BranchSlots,
    pub sensing: u32,
}

impl CcvsSlots {
    /// The `(row, col)` pairs of the stamp.
    pub fn entries(p: u32, m: u32, s: u32, b: u32) -> [(u32, u32); 5] {
        [(p, b), (m, b), (b, p), (b, m), (b, s)]
    }

    /// The slots of a source between `p` and `m`, sensing the branch `s`,
    /// with the branch unknown `b`.
    pub fn new(pattern: &Pattern, p: u32, m: u32, s: u32, b: u32) -> Self {
        let sensing = pattern.slot_or_ground(b, s);
        Self {
            branch: BranchSlots::new(pattern, p, m, b),
            sensing,
        }
    }

    /// Stamps one source.
    pub fn stamp<T: Scalar>(self, gain: T, m: &mut Matrix<T>) {
        self.write_matrix(gain, m);
        m.add_rhs(self.branch.rhs, T::ZERO);
    }

    pub(crate) fn write_matrix<T: StampValue>(self, gain: T, m: &mut Matrix<T>) {
        self.branch.write_matrix(m);
        m.add(self.sensing, -gain);
    }
}

/// A current-controlled current source: the current from `p` to `m` is
/// `gain * i(s)`. It leaves node `p` and enters node `m`: `A[p][s] += gain`,
/// `A[m][s] -= gain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CccsSlots {
    pub ps: u32,
    pub ms: u32,
}

impl CccsSlots {
    /// The `(row, col)` pairs of the stamp, in the order of the fields.
    pub fn entries(p: u32, m: u32, s: u32) -> [(u32, u32); 2] {
        [(p, s), (m, s)]
    }

    /// The slots of a source between `p` and `m`, sensing the branch `s`.
    pub fn new(pattern: &Pattern, p: u32, m: u32, s: u32) -> Self {
        let [ps, ms] = Self::entries(p, m, s).map(|(row, col)| pattern.slot_or_ground(row, col));
        Self { ps, ms }
    }

    /// Stamps one source.
    pub fn stamp<T: Scalar>(self, gain: T, m: &mut Matrix<T>) {
        self.write_matrix(gain, m);
    }

    pub(crate) fn write_matrix<T: StampValue>(self, gain: T, m: &mut Matrix<T>) {
        m.add(self.ps, gain.clone());
        m.add(self.ms, -gain);
    }
}

/// A coupling between the branches `a` and `b` of two inductors: the branch
/// equations gain `A[a][b] -= mutual` and `A[b][a] -= mutual`, where
/// `mutual` is the mutual inductance times the same coefficient of `di/dt`
/// the inductors use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CouplingSlots {
    pub ab: u32,
    pub ba: u32,
}

impl CouplingSlots {
    /// The `(row, col)` pairs of the stamp, in the order of the fields.
    pub fn entries(a: u32, b: u32) -> [(u32, u32); 2] {
        [(a, b), (b, a)]
    }

    /// The slots of a coupling between the branch unknowns `a` and `b`.
    pub fn new(pattern: &Pattern, a: u32, b: u32) -> Self {
        let [ab, ba] = Self::entries(a, b).map(|(row, col)| pattern.slot_or_ground(row, col));
        Self { ab, ba }
    }

    /// Stamps one coupling.
    pub fn stamp<T: Scalar>(self, mutual: T, m: &mut Matrix<T>) {
        m.add(self.ab, -mutual);
        m.add(self.ba, -mutual);
    }
}

/// Stamps one admittance `y[k]` per element.
pub fn admittances<T: Scalar>(slots: &[AdmittanceSlots], y: &[T], m: &mut Matrix<T>) {
    assert_eq!(slots.len(), y.len(), "one admittance per element");
    for (slots, &y) in slots.iter().zip(y) {
        slots.stamp(y, m);
    }
}

/// Stamps one current `i[k]` per element, each flowing from `p` to `m`.
pub fn currents<T: Scalar>(slots: &[CurrentSlots], i: &[T], m: &mut Matrix<T>) {
    assert_eq!(slots.len(), i.len(), "one current per element");
    for (slots, &i) in slots.iter().zip(i) {
        slots.stamp(i, m);
    }
}

/// Stamps one voltage source per element, each holding `value[k]` volts.
pub fn voltage_sources<T: Scalar>(slots: &[BranchSlots], value: &[T], m: &mut Matrix<T>) {
    assert_eq!(slots.len(), value.len(), "one value per element");
    for (slots, &value) in slots.iter().zip(value) {
        slots.stamp(value, m);
    }
}

/// Stamps one inductor per element with `impedance[k]` and the history
/// term `rhs[k]` of its branch equation.
pub fn inductors<T: Scalar>(
    slots: &[InductorSlots],
    impedance: &[T],
    rhs: &[T],
    m: &mut Matrix<T>,
) {
    assert_eq!(slots.len(), impedance.len(), "one impedance per element");
    assert_eq!(slots.len(), rhs.len(), "one history term per element");
    for ((slots, &impedance), &rhs) in slots.iter().zip(impedance).zip(rhs) {
        slots.stamp(impedance, rhs, m);
    }
}

/// Stamps one voltage-controlled voltage source per element.
pub fn vcvs<T: Scalar>(slots: &[VcvsSlots], gain: &[T], m: &mut Matrix<T>) {
    assert_eq!(slots.len(), gain.len(), "one gain per element");
    for (slots, &gain) in slots.iter().zip(gain) {
        slots.stamp(gain, m);
    }
}

/// Stamps one voltage-controlled current source per element.
pub fn vccs<T: Scalar>(slots: &[VccsSlots], gain: &[T], m: &mut Matrix<T>) {
    assert_eq!(slots.len(), gain.len(), "one gain per element");
    for (slots, &gain) in slots.iter().zip(gain) {
        slots.stamp(gain, m);
    }
}

/// Stamps one current-controlled voltage source per element.
pub fn ccvs<T: Scalar>(slots: &[CcvsSlots], gain: &[T], m: &mut Matrix<T>) {
    assert_eq!(slots.len(), gain.len(), "one gain per element");
    for (slots, &gain) in slots.iter().zip(gain) {
        slots.stamp(gain, m);
    }
}

/// Stamps one current-controlled current source per element.
pub fn cccs<T: Scalar>(slots: &[CccsSlots], gain: &[T], m: &mut Matrix<T>) {
    assert_eq!(slots.len(), gain.len(), "one gain per element");
    for (slots, &gain) in slots.iter().zip(gain) {
        slots.stamp(gain, m);
    }
}

/// Stamps one coupling per element, each with the mutual `impedance[k]`,
/// the mutual inductance times the coefficient of `di/dt`.
pub fn couplings<T: Scalar>(slots: &[CouplingSlots], impedance: &[T], m: &mut Matrix<T>) {
    assert_eq!(
        slots.len(),
        impedance.len(),
        "one mutual impedance per element"
    );
    for (slots, &impedance) in slots.iter().zip(impedance) {
        slots.stamp(impedance, m);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::super::pattern::NO_SLOT;
    use super::super::scalar::Complex;
    use super::*;

    /// Every entry the stamps below write, over unknowns 0 to 3.
    fn pattern() -> Arc<Pattern> {
        let entries = [
            AdmittanceSlots::entries(0, 1).to_vec(),
            BranchSlots::entries(0, 1, 2).to_vec(),
            InductorSlots::entries(0, 1, 2).to_vec(),
            VcvsSlots::entries(0, 1, 2, 3, 2).to_vec(),
            VccsSlots::entries(0, 1, NO_SLOT, 3).to_vec(),
            CcvsSlots::entries(0, 1, 3, 2).to_vec(),
            CccsSlots::entries(0, 1, 3).to_vec(),
            CouplingSlots::entries(2, 3).to_vec(),
            InductorSlots::entries(NO_SLOT, 0, 3).to_vec(),
        ]
        .concat();
        Arc::new(Pattern::from_entries(4, entries))
    }

    #[test]
    fn the_pattern_holds_every_entry_of_every_stamp() {
        let p = pattern();
        assert_eq!(p.nonzeros(), 15);
        let lists = [
            AdmittanceSlots::entries(0, 1).to_vec(),
            BranchSlots::entries(0, 1, 2).to_vec(),
            InductorSlots::entries(0, 1, 2).to_vec(),
            VcvsSlots::entries(0, 1, 2, 3, 2).to_vec(),
            VccsSlots::entries(0, 1, 2, 3).to_vec(),
            CcvsSlots::entries(0, 1, 3, 2).to_vec(),
            CccsSlots::entries(0, 1, 3).to_vec(),
            CouplingSlots::entries(2, 3).to_vec(),
        ];
        for list in lists {
            for (row, col) in list {
                assert!(
                    p.slot(row, col).is_some(),
                    "({row}, {col}) is missing from the pattern"
                );
            }
        }
    }

    #[test]
    fn ground_entries_have_no_slot() {
        let p = pattern();
        let r = AdmittanceSlots::new(&p, 0, NO_SLOT);
        assert_eq!(r.pp, p.slot(0, 0).unwrap());
        assert_eq!((r.pm, r.mp, r.mm), (NO_SLOT, NO_SLOT, NO_SLOT));
        let l = InductorSlots::new(&p, NO_SLOT, 0, 3);
        assert_eq!((l.branch.pb, l.branch.mb), (NO_SLOT, p.slot(0, 3).unwrap()));
        assert_eq!(
            (l.branch.bp, l.branch.bm, l.branch.rhs),
            (NO_SLOT, p.slot(3, 0).unwrap(), 3)
        );
        assert_eq!(l.impedance, p.slot(3, 3).unwrap());
    }

    #[test]
    fn every_kernel_writes_its_stamp() {
        let p = pattern();
        let admittance = AdmittanceSlots::new(&p, 0, 1);
        let current = CurrentSlots::new(0, NO_SLOT);
        let branch = BranchSlots::new(&p, 0, 1, 2);
        let inductor = InductorSlots::new(&p, 0, 1, 2);
        let vcvs_slots = VcvsSlots::new(&p, 0, 1, 2, 3, 2);
        let vccs_slots = VccsSlots::new(&p, 0, 1, NO_SLOT, 3);
        let ccvs_slots = CcvsSlots::new(&p, 0, 1, 3, 2);
        let cccs_slots = CccsSlots::new(&p, 0, 1, 3);
        let coupling = CouplingSlots::new(&p, 2, 3);

        let mut m = Matrix::<f64>::zeros(Arc::clone(&p));
        admittances(
            &[admittance, AdmittanceSlots::new(&p, 0, 1)],
            &[1.0, 10.0],
            &mut m,
        );
        currents(&[current], &[5.0], &mut m);
        voltage_sources(&[branch], &[7.0], &mut m);
        inductors(&[inductor], &[2.0], &[9.0], &mut m);
        vcvs(&[vcvs_slots], &[3.0], &mut m);
        vccs(&[vccs_slots], &[0.5], &mut m);
        ccvs(&[ccvs_slots], &[4.0], &mut m);
        cccs(&[cccs_slots], &[6.0], &mut m);
        couplings(&[coupling], &[8.0], &mut m);

        // Admittances 1 and 10 between 0 and 1: A[0][0] = A[1][1] = 11,
        // A[0][1] = A[1][0] = -11.
        // Current 5 from 0 to ground: b[0] = -5.
        // Source 7 V, branch 2: A[0][2] += 1, A[1][2] -= 1, A[2][0] += 1,
        // A[2][1] -= 1, b[2] = 7.
        // Inductor, branch 2: the same four, A[2][2] -= 2, b[2] += 9.
        // VCVS gain 3 sensing v(2) - v(3), branch 2: the same four,
        // A[2][2] -= 3, A[2][3] += 3.
        // VCCS gain 0.5 from 0 to 1 sensing v(ground) - v(3): the current
        // -0.5 v(3) leaves node 0 and enters node 1, so A[0][3] -= 0.5,
        // A[1][3] += 0.5.
        // CCVS gain 4 sensing branch 3, branch 2: the same four,
        // A[2][3] -= 4. Four branches in all end in column 2 and row 2.
        // CCCS gain 6 from 0 to 1 sensing branch 3: likewise A[0][3] += 6,
        // A[1][3] -= 6.
        // Coupling 8 between branches 2 and 3: A[2][3] -= 8, A[3][2] -= 8.
        let expected = [
            [11.0, -11.0, 4.0, -0.5 + 6.0],
            [-11.0, 11.0, -4.0, 0.5 - 6.0],
            [4.0, -4.0, -2.0 - 3.0, 3.0 - 4.0 - 8.0],
            [0.0, 0.0, -8.0, 0.0],
        ];
        for (row, expected_row) in expected.iter().enumerate() {
            for (col, &value) in expected_row.iter().enumerate() {
                assert_eq!(m.get(row, col), value, "A[{row}][{col}]");
            }
        }
        assert_eq!(m.rhs_values(), &[-5.0, 0.0, 16.0, 0.0]);
    }

    #[test]
    fn kernels_take_complex_values() {
        let p = Arc::new(Pattern::from_entries(2, AdmittanceSlots::entries(0, 1)));
        let mut m = Matrix::<Complex>::zeros(Arc::clone(&p));
        let j = Complex::I;
        admittances(&[AdmittanceSlots::new(&p, 0, 1)], &[j * 2.0], &mut m);
        assert_eq!(m.get(0, 0), j * 2.0);
        assert_eq!(m.get(0, 1), j * -2.0);
        assert_eq!(m.get(1, 0), -(j * 2.0));
        assert_eq!(m.get(1, 1), j * 2.0);
    }

    #[test]
    #[should_panic(expected = "one admittance per element")]
    fn a_kernel_refuses_mismatched_arrays() {
        let p = Arc::new(Pattern::from_entries(2, AdmittanceSlots::entries(0, 1)));
        let mut m = Matrix::<f64>::zeros(Arc::clone(&p));
        admittances(&[AdmittanceSlots::new(&p, 0, 1)], &[1.0, 2.0], &mut m);
    }
}
