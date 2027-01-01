//! Run user scripts locally with a hard timeout and captured output.

use crate::model::ScriptLang;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

const RUN_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_OUTPUT_CHARS: usize = 24_000;

#[derive(Clone, Debug)]
pub struct RunOutcome {
    pub output: String,
    pub success: bool,
    pub timed_out: bool,
    pub duration_ms: u128,
}

/// Spawn a script run on a background thread and return the channel that will
/// deliver its outcome. The UI polls this channel without blocking.
pub fn spawn_script(lang: ScriptLang, code: String, run_dir: &Path) -> Receiver<RunOutcome> {
    let (tx, rx) = mpsc::channel();
    let dir = run_dir.to_path_buf();
    thread::spawn(move || {
        let outcome = execute(lang, &code, &dir);
        let _ = tx.send(outcome);
    });
    rx
}

fn execute(lang: ScriptLang, code: &str, run_dir: &Path) -> RunOutcome {
    let started = Instant::now();
    if let Err(e) = std::fs::create_dir_all(run_dir) {
        return RunOutcome {
            output: format!("Could not create the run folder:\n{e}"),
            success: false,
            timed_out: false,
            duration_ms: started.elapsed().as_millis(),
        };
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let script_path = run_dir.join(format!("run_{stamp}.{}", lang.extension()));
    if let Err(e) = std::fs::write(&script_path, code) {
        return RunOutcome {
            output: format!("Could not write the temporary script:\n{e}"),
            success: false,
            timed_out: false,
            duration_ms: started.elapsed().as_millis(),
        };
    }

    let mut command = match lang {
        ScriptLang::JavaScript => {
            let mut c = Command::new("node");
            c.arg(&script_path);
            c
        }
        ScriptLang::Python => {
            let mut c = Command::new("python");
            c.arg("-u").arg(&script_path);
            c
        }
        ScriptLang::PowerShell => {
            let mut c = Command::new("powershell");
            c.args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(&script_path);
            c
        }
    };
    command
        .current_dir(run_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            let hint = match lang {
                ScriptLang::JavaScript => "Install Node.js and make sure `node` is on your PATH.",
                ScriptLang::Python => "Install Python and make sure `python` is on your PATH.",
                ScriptLang::PowerShell => "Windows PowerShell should be available as `powershell`.",
            };
            return RunOutcome {
                output: format!(
                    "Could not start {}: {}\n\n{}",
                    lang.runner_name(),
                    e,
                    hint
                ),
                success: false,
                timed_out: false,
                duration_ms: started.elapsed().as_millis(),
            };
        }
    };

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let out_reader = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stdout_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });
    let err_reader = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stderr_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });

    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if started.elapsed() >= RUN_TIMEOUT {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(25));
            }
            Err(_) => {
                let _ = child.kill();
                break None;
            }
        }
    };

    let out_bytes = out_reader.join().unwrap_or_default();
    let err_bytes = err_reader.join().unwrap_or_default();
    let mut stdout = String::from_utf8_lossy(&out_bytes).replace("\r\n", "\n");
    let mut stderr = String::from_utf8_lossy(&err_bytes).replace("\r\n", "\n");
    stdout = stdout.trim_end().to_string();
    stderr = stderr.trim_end().to_string();

    let mut output = String::new();
    if !stdout.is_empty() {
        output.push_str(&stdout);
    }
    if !stderr.is_empty() {
        if !output.is_empty() {
            output.push('\n');
        }
        output.push_str(&stderr);
    }

    let success = status.map(|s| s.success()).unwrap_or(false) && !timed_out;
    if timed_out {
        output.push_str(&format!(
            "\n\n⏱ Timed out after {} seconds. The process was stopped.",
            RUN_TIMEOUT.as_secs()
        ));
    } else if output.is_empty() {
        output = if success {
            "Script finished with no output.".into()
        } else {
            match status {
                Some(s) => format!("Script exited with {}.", s),
                None => "Script did not finish.".into(),
            }
        };
    }

    // Keep the console responsive even if a script prints a novel.
    let char_count = output.chars().count();
    if char_count > MAX_OUTPUT_CHARS {
        let mut truncated: String = output.chars().take(MAX_OUTPUT_CHARS).collect();
        truncated.push_str("\n\n… output truncated by Planme …");
        output = truncated;
    }

    RunOutcome {
        output: output.trim_end().to_string(),
        success,
        timed_out,
        duration_ms: started.elapsed().as_millis(),
    }
}
