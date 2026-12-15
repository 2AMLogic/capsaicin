use std::ffi::CStr;
use std::fs;
use std::io;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stat {
    pub running: bool,
    pub utime_ticks: u64,
    pub stime_ticks: u64,
    pub threads: u64,
    pub rss_pages: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Io {
    pub rchar: u64,
    pub wchar: u64,
}

pub fn read_stat(pid: i32) -> io::Result<Stat> {
    let text = fs::read_to_string(format!("/proc/{pid}/stat"))?;
    let fields: Vec<&str> = text
        .rsplit_once(')')
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no command field"))?
        .1
        .split_whitespace()
        .collect();
    let number = |index: usize| -> io::Result<u64> {
        fields
            .get(index)
            .and_then(|f| f.parse::<u64>().ok())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "short /proc stat"))
    };
    let state = fields.first().copied().unwrap_or("?");
    Ok(Stat {
        running: state == "R",
        utime_ticks: number(11)?,
        stime_ticks: number(12)?,
        threads: number(17)?,
        rss_pages: number(21)?,
    })
}

pub fn read_io(pid: i32) -> io::Result<Io> {
    let text = fs::read_to_string(format!("/proc/{pid}/io"))?;
    let value = |key: &str| -> io::Result<u64> {
        text.lines()
            .find_map(|line| {
                line.strip_prefix(key)
                    .and_then(|rest| rest.trim().parse::<u64>().ok())
            })
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, format!("no {key} in /proc io"))
            })
    };
    Ok(Io {
        rchar: value("rchar:")?,
        wchar: value("wchar:")?,
    })
}

/// The time the task `pid` has run on a CPU, in nanoseconds: the first
/// field of `/proc/<pid>/schedstat`, which the kernel prints only with its
/// scheduler statistics enabled.
pub fn read_schedstat(pid: i32) -> io::Result<u64> {
    let text = fs::read_to_string(format!("/proc/{pid}/schedstat"))?;
    text.split_whitespace()
        .next()
        .and_then(|first| first.parse::<u64>().ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no runtime in /proc schedstat"))
}

pub fn ticks_to_seconds(ticks: u64) -> f64 {
    ticks as f64 / sysconf(libc::_SC_CLK_TCK) as f64
}

pub fn pages_to_kilobytes(pages: u64) -> u64 {
    pages * page_size() / 1024
}

pub fn page_size() -> u64 {
    sysconf(libc::_SC_PAGESIZE) as u64
}

fn sysconf(name: libc::c_int) -> i64 {
    unsafe { libc::sysconf(name) }
}

pub fn cpu_model() -> Option<String> {
    let info = fs::read_to_string("/proc/cpuinfo").ok()?;
    info.lines()
        .find_map(|line| line.strip_prefix("model name\t: "))
        .map(|model| model.trim_end().to_owned())
}

pub fn logical_cpus() -> Option<u64> {
    let info = fs::read_to_string("/proc/cpuinfo").ok()?;
    Some(
        info.lines()
            .filter(|line| line.starts_with("processor"))
            .count() as u64,
    )
}

pub fn kernel_release() -> Option<String> {
    let mut utsname: libc::utsname = unsafe { std::mem::zeroed() };
    let status = unsafe { libc::uname(&mut utsname) };
    if status != 0 {
        return None;
    }
    let release = unsafe { CStr::from_ptr(utsname.release.as_ptr()) };
    release.to_str().ok().map(str::to_owned)
}
