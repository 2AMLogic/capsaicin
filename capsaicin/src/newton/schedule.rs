//! The schedules of the stepping aids: which gmin and which source scale
//! each step solves at, and how a failed step is retried.

/// The gmin of one step is the previous gmin divided by this, until a step
/// fails.
const GMIN_FACTOR: f64 = 10.0;
/// A failed step takes the square root of the factor. Closer to one than
/// this, the retry would change nothing and gmin stepping gives up.
const GMIN_MIN_FACTOR: f64 = 1.0 + 1e-3;
/// A failed source step halves its raise. Below this fraction of the full
/// source scale source stepping gives up.
const SOURCE_MIN_RAISE: f64 = 1e-6;

/// The gmin values of gmin stepping.
///
/// The first solve is at the final gmin raised by `decades` decades. Each
/// step divides the gmin by a factor of ten down to the final gmin, using
/// the solution of the step before as the initial guess. A failed step is
/// retried from the last converged solution with the factor's square
/// root, until the factor is close to one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GminSchedule {
    final_gmin: f64,
    start: Option<f64>,
    current: Option<f64>,
    factor: f64,
    steps: usize,
}

impl GminSchedule {
    /// The schedule that starts `decades` above `final_gmin`. A negative
    /// or nonfinite conductance, or an unrepresentable start, yields no steps.
    pub fn new(final_gmin: f64, decades: usize) -> Self {
        // Scale the conductance itself: 10^310 overflows even though
        // 10^-12 S raised by 310 decades is representable.
        let mut start = final_gmin;
        if start > 0.0 {
            for _ in 0..decades {
                start *= GMIN_FACTOR;
                if !start.is_finite() {
                    break;
                }
            }
        }
        Self {
            final_gmin,
            start: (start.is_finite() && start >= 0.0).then_some(start),
            current: None,
            factor: GMIN_FACTOR,
            steps: 0,
        }
    }

    /// The gmin of the next solve, or `None` once the final gmin has been
    /// solved at.
    pub fn next(&self) -> Option<f64> {
        let Some(current) = self.current else {
            return self.start;
        };
        if current <= self.final_gmin {
            return None;
        }
        // A subnormal can round back to itself after a retreat.
        let next = (current / self.factor).min(current.next_down());
        Some(if next <= self.final_gmin * (1.0 + 1e-12) {
            self.final_gmin
        } else {
            next
        })
    }

    /// Records that the solve at the last [`next`](Self::next) converged.
    pub fn advance(&mut self) {
        if let Some(gmin) = self.next() {
            if self.current.is_some() {
                self.steps += 1;
            }
            self.current = Some(gmin);
        }
    }

    /// Records that the solve at the last [`next`](Self::next) failed, and
    /// returns whether a smaller step from the last converged solve
    /// remains.
    pub fn retreat(&mut self) -> bool {
        if self.current.is_none() {
            return false;
        }
        self.factor = self.factor.sqrt();
        self.factor > GMIN_MIN_FACTOR
    }

    /// The gmin reductions completed so far.
    pub fn steps(&self) -> usize {
        self.steps
    }
}

/// The source scales of source stepping.
///
/// Independent sources are scaled by a factor that starts at zero and
/// rises by `1 / steps` a step up to one, each solve starting from the
/// solution of the step before. A failed step halves the raise and is
/// retried from the last converged solution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SourceSchedule {
    alpha: Option<f64>,
    raise: f64,
}

impl SourceSchedule {
    /// The schedule of `steps` raises between zero and one.
    pub fn new(steps: usize) -> Self {
        Self {
            alpha: None,
            raise: 1.0 / steps as f64,
        }
    }

    /// Whether the raise is finite and positive. `SourceSchedule::new(0)`
    /// is not: its raise is infinite and no retreat can shrink it.
    pub fn is_valid(&self) -> bool {
        self.raise.is_finite() && self.raise > 0.0
    }

    /// The source scale of the next solve, or `None` once the sources
    /// have been solved at full scale.
    pub fn next(&self) -> Option<f64> {
        match self.alpha {
            None => Some(0.0),
            Some(alpha) if alpha < 1.0 => Some({
                // The raises sum to one up to round-off; the last is the
                // full scale itself.
                let next = alpha + self.raise;
                if next >= 1.0 - 1e-9 {
                    1.0
                } else {
                    next
                }
            }),
            Some(_) => None,
        }
    }

    /// Records that the solve at the last [`next`](Self::next) converged.
    pub fn advance(&mut self) {
        if let Some(alpha) = self.next() {
            self.alpha = Some(alpha);
        }
    }

    /// Records that the solve at the last [`next`](Self::next) failed, and
    /// returns whether a smaller raise remains.
    pub fn retreat(&mut self) -> bool {
        if self.alpha.is_none() || !self.is_valid() {
            return false;
        }
        self.raise *= 0.5;
        self.raise >= SOURCE_MIN_RAISE
    }
}
