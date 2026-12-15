#![forbid(unsafe_code)]
//! SigmaOS-acct — process accounting CLI with persistent record store.
//!
//! Commands:
//!   start <pid> <comm> <uid> <gid> [args...]
//!   update <pid> <cpu> <mem> <disk> <net>
//!   end <pid> <exit-status>
//!   list [user <uid>]
//!   top-cpu [n] | top-mem [n]
//!   stats
//!
//! Store: `--file PATH`, `$SIGMAOS_ACCT_FILE`, else
//! `$XDG_STATE_HOME/sigmaos/acct.json`.

use sigmaos_acct::AccountingManager;
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-acct: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-acct [--file PATH] <command>\n\
         \n\
         commands:\n\
         \x20 start <pid> <comm> <uid> <gid> [args...]\n\
         \x20 update <pid> <cpu> <mem> <disk> <net>\n\
         \x20 end <pid> <exit-status>\n\
         \x20 list [user <uid>]\n\
         \x20 top-cpu [n] | top-mem [n]\n\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn store_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_ACCT_FILE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/acct.json"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/acct.json"))
        })
        .unwrap_or_else(|| PathBuf::from("acct.json"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--file" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--file requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match store_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut mgr = match AccountingManager::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let (cmd, rest) = match rest.split_first() {
        Some((c, sub)) => (c.as_str(), sub),
        None => usage(),
    };

    let mut dirty = false;
    match cmd {
        "start" => {
            let (pid, comm, uid, gid) = match (rest.first(), rest.get(1), rest.get(2), rest.get(3))
            {
                (Some(p), Some(c), Some(u), Some(g)) => {
                    let pid: u32 = match p.parse() {
                        Ok(v) => v,
                        Err(_) => return fail("bad pid: {p}"),
                    };
                    let uid: u32 = match u.parse() {
                        Ok(v) => v,
                        Err(_) => return fail("bad uid: {u}"),
                    };
                    let gid: u32 = match g.parse() {
                        Ok(v) => v,
                        Err(_) => return fail("bad gid: {g}"),
                    };
                    (pid, c.clone(), uid, gid)
                }
                _ => usage(),
            };
            let args: Vec<String> = rest.iter().skip(4).cloned().collect();
            if !mgr.start_process(pid, comm, uid, gid, args) {
                return fail("process {pid} already tracked");
            }
            dirty = true;
        }
        "update" => {
            if rest.len() != 5 {
                usage();
            }
            let pid: u32 = match rest[0].parse() {
                Ok(v) => v,
                Err(_) => return fail(format!("bad pid: {}", rest[0])),
            };
            let mut vals = [0u64; 4];
            for (i, name) in ["cpu", "mem", "disk", "net"].iter().enumerate() {
                match rest[i + 1].parse() {
                    Ok(v) => vals[i] = v,
                    Err(_) => return fail(format!("bad {name}: {}", rest[i + 1])),
                }
            }
            if !mgr.update_process(pid, vals[0], vals[1], vals[2], vals[3]) {
                return fail("process {pid} not tracked");
            }
            dirty = true;
        }
        "end" => {
            let (pid, status) = match (rest.first(), rest.get(1)) {
                (Some(p), Some(s)) => {
                    let pid: u32 = match p.parse() {
                        Ok(v) => v,
                        Err(_) => return fail("bad pid: {p}"),
                    };
                    let status: i32 = match s.parse() {
                        Ok(v) => v,
                        Err(_) => return fail("bad status: {s}"),
                    };
                    (pid, status)
                }
                _ => usage(),
            };
            if !mgr.end_process(pid, status) {
                return fail("process {pid} not tracked");
            }
            dirty = true;
        }
        "list" => {
            let procs = if rest.len() == 2 && rest[0] == "user" {
                match rest[1].parse::<u32>() {
                    Ok(uid) => mgr.get_processes_by_user(uid),
                    Err(_) => return fail(format!("bad uid: {}", rest[1])),
                }
            } else {
                mgr.get_all_processes()
            };
            for p in procs {
                println!(
                    "{}\t{}\tuid={}\tcpu={}\tmem={}\tdur={}s",
                    p.pid,
                    p.comm,
                    p.uid,
                    p.cpu_time,
                    p.memory_usage,
                    p.end_time.saturating_sub(p.start_time)
                );
            }
        }
        "top-cpu" | "top-mem" => {
            let n: usize = rest.first().and_then(|s| s.parse().ok()).unwrap_or(10);
            let procs = if cmd == "top-cpu" {
                mgr.get_top_processes_by_cpu(n)
            } else {
                mgr.get_top_processes_by_memory(n)
            };
            for p in procs {
                println!(
                    "{}\t{}\tcpu={}\tmem={}",
                    p.pid, p.comm, p.cpu_time, p.memory_usage
                );
            }
        }
        "stats" => {
            let st = mgr.get_statistics();
            println!("processes: {}", st.total_processes);
            println!("total_cpu_time: {}", st.total_cpu_time);
            println!("total_memory_usage: {}", st.total_memory_usage);
            println!("avg_cpu_time: {:.2}", st.avg_cpu_time);
            println!("avg_memory_usage: {:.2}", st.avg_memory_usage);
        }
        _ => usage(),
    }

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    ExitCode::SUCCESS
}
