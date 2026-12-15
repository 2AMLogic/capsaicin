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

fn spawn_sampler(pid: i32, done: Arc<AtomicBool>, period: Duration) -> JoinHandle<SamplerSummary> {
    std::thread::spawn(move || {
        let mut summary = SamplerSummary::default();
        while !done.load(Ordering::SeqCst) {
            let Ok(stat) = procfs::read_stat(pid) else {
                break;
            };
            let Stat {
                running,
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
            if let Ok(io) = procfs::read_io(pid) {
                summary.bytes_read = io.rchar;
                summary.bytes_written = io.wchar;
            }
            std::thread::sleep(period);
        }
        summary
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
    let sampler = spawn_sampler(pid, done.clone(), sample_period);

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
    let sampler = sampler.join().expect("sampler thread");
    std::mem::forget(child);

    Ok(Run {
        wall_s,
        exit: exit_status(status),
        rusage: rusage(&usage),
        stdout,
        stdout_arrivals,
        stderr,
        sampler,
    })
}
