use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::procfs::{self, Stat};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SamplerSummary {
    pub samples: usize,
    pub running: usize,
    pub peak_threads: u64,
    pub peak_rss_kb: u64,
    pub bytes_read: u64,
    pub bytes_written: u64,
}

impl SamplerSummary {
    pub fn on_cpu_fraction(&self) -> f64 {
        if self.samples == 0 {
            0.0
        } else {
            self.running as f64 / self.samples as f64
        }
    }
}

/// One look at the oracle: when it was taken, how much CPU time the process
/// had used, whether it was running, and how many bytes it had written.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sample {
    /// Seconds after the spawn.
    pub t_s: f64,
    /// CPU time of the whole process in clock ticks, from `/proc/<pid>/stat`.
    pub cpu_ticks: u64,
    /// CPU time of the main thread in nanoseconds, from `/proc/<pid>/schedstat`,
    /// where the kernel prints it.
    pub cpu_ns: Option<u64>,
    pub running: bool,
    pub wchar: u64,
}

/// What the samples say about one interval of a run: the CPU time between
/// the samples nearest to its two boundaries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub start_s: f64,
    pub end_s: f64,
    /// When the bracketing samples were taken: the last one not after the
    /// start and the first one not before the end, or the run's first or
    /// last sample when the boundary is past them.
    pub before_s: f64,
    pub after_s: f64,
    /// CPU time the process used between those samples.
    pub cpu_s: f64,
    /// `schedstat` (nanoseconds) or `ticks` (clock ticks of the process).
    pub cpu_clock: &'static str,
    pub samples: usize,
    pub on_cpu_fraction: f64,
    /// Bytes the process had written by the sample before the interval.
    pub written_before_bytes: u64,
    /// Bytes written between the bracketing samples, the after sample
    /// included.
    pub written_inside_bytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rusage {
    pub user_s: f64,
    pub sys_s: f64,
    pub max_rss_kb: u64,
    pub minor_faults: u64,
    pub major_faults: u64,
    pub voluntary_switches: u64,
    pub involuntary_switches: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exit {
    pub code: Option<i32>,
    pub signal: Option<i32>,
}

impl Exit {
    pub fn success(self) -> bool {
        self.code == Some(0)
    }
}

#[derive(Debug)]
pub struct Run {
    pub wall_s: f64,
    pub exit: Exit,
    pub rusage: Rusage,
    pub stdout: Vec<u8>,
    pub stdout_arrivals: Vec<(usize, f64)>,
    pub stderr: Vec<u8>,
    pub sampler: SamplerSummary,
    pub timeline: Vec<Sample>,
}

impl Run {
    pub fn stdout_time_at(&self, offset: usize) -> Option<f64> {
        self.stdout_arrivals
            .iter()
            .find(|(end, _)| *end > offset)
            .map(|(_, t)| *t)
    }

    pub fn stdout_text(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }

    pub fn stderr_text(&self) -> String {
        String::from_utf8_lossy(&self.stderr).into_owned()
    }

    /// The median time between two samples, in milliseconds.
    pub fn sample_period_ms(&self) -> Option<f64> {
        let times: Vec<f64> = self.timeline.iter().map(|s| s.t_s).collect();
        let gaps: Vec<f64> = times
            .windows(2)
            .filter(|w| w[1] > w[0])
            .map(|w| w[1] - w[0])
            .collect();
        median(&gaps).map(|gap| gap * 1e3)
    }

    /// What the samples say about the interval from `start_s` to `end_s`.
    /// `None` when the run has no samples, or none between the two. The CPU
    /// time comes from the thread's nanosecond counter when the process ran
    /// on one thread and the kernel prints it, else from the process's clock
    /// ticks, whose resolution is `tick_s`.
    pub fn interval(&self, start_s: f64, end_s: f64, tick_s: f64) -> Option<Interval> {
        let before = self
            .timeline
            .iter()
            .rev()
            .find(|sample| sample.t_s <= start_s)
            .or(self.timeline.first())?;
        let after = self
            .timeline
            .iter()
            .find(|sample| sample.t_s >= end_s)
            .or(self.timeline.last())?;
        if after.t_s <= before.t_s {
            return None;
        }
        let inside: Vec<&Sample> = self
            .timeline
            .iter()
            .filter(|sample| sample.t_s > before.t_s && sample.t_s < after.t_s)
            .collect();
        let (cpu_s, cpu_clock) = match (self.sampler.peak_threads <= 1, before.cpu_ns, after.cpu_ns)
        {
            (true, Some(a), Some(b)) => ((b.saturating_sub(a)) as f64 / 1e9, "schedstat"),
            _ => (
                after.cpu_ticks.saturating_sub(before.cpu_ticks) as f64 * tick_s,
                "ticks",
            ),
        };
        let running = inside.iter().filter(|sample| sample.running).count();
        Some(Interval {
            start_s,
            end_s,
            before_s: before.t_s,
            after_s: after.t_s,
            cpu_s,
            cpu_clock,
            samples: inside.len(),
            on_cpu_fraction: if inside.is_empty() {
                0.0
            } else {
                running as f64 / inside.len() as f64
            },
            written_before_bytes: before.wchar,
            written_inside_bytes: after.wchar.saturating_sub(before.wchar),
        })
    }
}

/// The median of `values`, `None` when there are none.
pub fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        Some(sorted[mid])
    } else {
        Some((sorted[mid - 1] + sorted[mid]) / 2.0)
    }
}

const PIPE_BUFFER: usize = 65536;

type ReadOutput = (Vec<u8>, Vec<(usize, f64)>);

fn spawn_reader<R: Read + Send + 'static>(
    mut pipe: R,
    started: Instant,
    timed: bool,
) -> JoinHandle<ReadOutput> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut arrivals = Vec::new();
        let mut buffer = [0u8; PIPE_BUFFER];
        loop {
            match pipe.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => {
                    bytes.extend_from_slice(&buffer[..n]);
                    if timed {
                        arrivals.push((bytes.len(), started.elapsed().as_secs_f64()));
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        (bytes, arrivals)
    })
}

fn spawn_sampler(
    pid: i32,
    started: Instant,
    done: Arc<AtomicBool>,
    period: Duration,
) -> JoinHandle<(SamplerSummary, Vec<Sample>)> {
    std::thread::spawn(move || {
        let mut summary = SamplerSummary::default();
        let mut timeline = Vec::new();
        while !done.load(Ordering::SeqCst) {
            let t_s = started.elapsed().as_secs_f64();
            let Ok(stat) = procfs::read_stat(pid) else {
                break;
            };
            let Stat {
                running,
                utime_ticks,
                stime_ticks,
                threads,
                rss_pages,
                ..
            } = stat;
            summary.samples += 1;
            summary.running += usize::from(running);
            summary.peak_threads = summary.peak_threads.max(threads);
            summary.peak_rss_kb = summary
                .peak_rss_kb
                .max(procfs::pages_to_kilobytes(rss_pages));
            let mut wchar = 0;
            if let Ok(io) = procfs::read_io(pid) {
                summary.bytes_read = io.rchar;
                summary.bytes_written = io.wchar;
                wchar = io.wchar;
            }
            timeline.push(Sample {
                t_s,
                cpu_ticks: utime_ticks + stime_ticks,
                cpu_ns: procfs::read_schedstat(pid).ok(),
                running,
                wchar,
            });
            std::thread::sleep(period);
        }
        (summary, timeline)
    })
}

fn exit_status(status: libc::c_int) -> Exit {
    if libc::WIFEXITED(status) {
        Exit {
            code: Some(libc::WEXITSTATUS(status)),
            signal: None,
        }
    } else if libc::WIFSIGNALED(status) {
        Exit {
            code: None,
            signal: Some(libc::WTERMSIG(status)),
        }
    } else {
        Exit {
            code: None,
            signal: None,
        }
    }
}

fn rusage(usage: &libc::rusage) -> Rusage {
    let seconds = |tv: libc::timeval| tv.tv_sec as f64 + tv.tv_usec as f64 / 1e6;
    Rusage {
        user_s: seconds(usage.ru_utime),
        sys_s: seconds(usage.ru_stime),
        max_rss_kb: usage.ru_maxrss.max(0) as u64,
        minor_faults: usage.ru_minflt.max(0) as u64,
        major_faults: usage.ru_majflt.max(0) as u64,
        voluntary_switches: usage.ru_nvcsw.max(0) as u64,
        involuntary_switches: usage.ru_nivcsw.max(0) as u64,
    }
}

pub fn run(command: &mut Command, sample_period: Duration) -> io::Result<Run> {
    let started = Instant::now();
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn()?;
    let pid = child.id() as libc::pid_t;
    let stdout = child.stdout.take().expect("stdout is piped");
    let stderr = child.stderr.take().expect("stderr is piped");
    let out_reader = spawn_reader(stdout, started, true);
    let err_reader = spawn_reader(stderr, started, false);

    let done = Arc::new(AtomicBool::new(false));
    let sampler = spawn_sampler(pid, started, done.clone(), sample_period);

    let mut status: libc::c_int = 0;
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    if unsafe { libc::wait4(pid, &mut status, 0, &mut usage) } < 0 {
        done.store(true, Ordering::SeqCst);
        return Err(io::Error::last_os_error());
    }
    let wall_s = started.elapsed().as_secs_f64();
    done.store(true, Ordering::SeqCst);

    let (stdout, stdout_arrivals) = out_reader.join().expect("stdout reader thread");
    let (stderr, _) = err_reader.join().expect("stderr reader thread");
    let (sampler, timeline) = sampler.join().expect("sampler thread");
    std::mem::forget(child);

    Ok(Run {
        wall_s,
        exit: exit_status(status),
        rusage: rusage(&usage),
        stdout,
        stdout_arrivals,
        stderr,
        sampler,
        timeline,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(t_s: f64, cpu_ticks: u64, cpu_ns: Option<u64>, running: bool, wchar: u64) -> Sample {
        Sample {
            t_s,
            cpu_ticks,
            cpu_ns,
            running,
            wchar,
        }
    }

    /// A one-threaded run of ten samples 1 ms apart, 2 ms of CPU each.
    fn one_thread_run() -> Run {
        let timeline: Vec<Sample> = (0..10)
            .map(|i| {
                sample(
                    i as f64 * 0.001,
                    0,
                    Some(i * 2_000_000),
                    i != 4,
                    if i < 6 { 100 } else { 500 },
                )
            })
            .collect();
        Run {
            wall_s: 0.01,
            exit: Exit {
                code: Some(0),
                signal: None,
            },
            rusage: Rusage::default(),
            stdout: Vec::new(),
            stdout_arrivals: Vec::new(),
            stderr: Vec::new(),
            sampler: SamplerSummary {
                samples: 10,
                running: 9,
                peak_threads: 1,
                ..SamplerSummary::default()
            },
            timeline,
        }
    }

    #[test]
    fn an_interval_takes_its_cpu_time_from_the_thread_counter() {
        let run = one_thread_run();
        let interval = run.interval(0.002, 0.006, 0.01).unwrap();
        assert_eq!(interval.cpu_clock, "schedstat");
        assert!((interval.cpu_s - 0.008).abs() < 1e-12, "{interval:?}");
        assert_eq!((interval.before_s, interval.after_s), (0.002, 0.006));
        assert_eq!(interval.samples, 3);
        assert!((interval.on_cpu_fraction - 2.0 / 3.0).abs() < 1e-12);
        assert_eq!(interval.written_before_bytes, 100);
        assert_eq!(
            interval.written_inside_bytes, 400,
            "the after sample counts"
        );
    }

    #[test]
    fn a_multithreaded_run_reads_the_process_ticks() {
        let mut run = one_thread_run();
        run.sampler.peak_threads = 4;
        run.timeline[2].cpu_ticks = 1;
        run.timeline[6].cpu_ticks = 4;
        let interval = run.interval(0.002, 0.006, 0.01).unwrap();
        assert_eq!(interval.cpu_clock, "ticks");
        assert!((interval.cpu_s - 0.03).abs() < 1e-12, "{interval:?}");
    }

    #[test]
    fn a_run_without_schedstat_reads_the_process_ticks() {
        let mut run = one_thread_run();
        for sample in &mut run.timeline {
            sample.cpu_ns = None;
        }
        run.timeline[2].cpu_ticks = 1;
        run.timeline[6].cpu_ticks = 4;
        let interval = run.interval(0.002, 0.006, 0.01).unwrap();
        assert_eq!(interval.cpu_clock, "ticks");
        assert!((interval.cpu_s - 0.03).abs() < 1e-12, "{interval:?}");
    }

    #[test]
    fn an_interval_ending_after_the_last_sample_is_bracketed_by_that_sample() {
        let run = one_thread_run();
        let interval = run.interval(0.004, 0.0095, 0.01).unwrap();
        assert!((interval.after_s - 0.009).abs() < 1e-12);
        assert!((interval.cpu_s - 0.010).abs() < 1e-12, "{interval:?}");
        assert_eq!(interval.written_inside_bytes, 400);
    }

    #[test]
    fn an_interval_is_measured_when_a_sample_lies_on_each_side() {
        let run = one_thread_run();
        let narrow = run.interval(0.0045, 0.0046, 0.01).unwrap();
        assert_eq!(narrow.samples, 0);
        assert!(run.interval(0.0, 0.005, 0.01).is_some());
        assert!(run_with_no_samples().interval(0.0, 0.001, 0.01).is_none());
    }

    #[test]
    fn the_median_takes_the_middle_value_or_the_mean_of_two() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[3.0]), Some(3.0));
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
    }

    #[test]
    fn the_sample_period_is_the_median_gap() {
        let run = one_thread_run();
        assert!((run.sample_period_ms().unwrap() - 1.0).abs() < 1e-9);
        assert_eq!(Run::sample_period_ms(&run_with_no_samples()), None);
    }

    fn run_with_no_samples() -> Run {
        Run {
            wall_s: 0.0,
            exit: Exit {
                code: Some(0),
                signal: None,
            },
            rusage: Rusage::default(),
            stdout: Vec::new(),
            stdout_arrivals: Vec::new(),
            stderr: Vec::new(),
            sampler: SamplerSummary::default(),
            timeline: Vec::new(),
        }
    }
}
