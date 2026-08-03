//! Getting a password into the process without leaving it lying around.
//!
//! # Why there is no `--password <VALUE>` flag
//!
//! Command-line arguments are visible to **every process on the machine**
//! (`ps aux`, `/proc/<pid>/cmdline`, Windows WMI), they land in your shell
//! history file, and they are captured by CI logs. A password passed as an
//! argument should be assumed public.
//!
//! The flag below is therefore named `--insecure-password`, and it prints a
//! warning every time. Naming is a security control: a reviewer skimming a
//! deploy script will notice `--insecure-password`, and will not notice
//! `--password`.
//!
//! # Ranked from best to worst
//!
//! 1. `--password-file` — a file with restrictive permissions. Best for
//!    automation; the secret never enters an argv or an environment block.
//! 2. `--password-stdin` — piped in. Good for `pass show x | zavion ...`.
//! 3. `--password-env` — an environment variable. Convenient in containers, but
//!    environments are inherited by child processes and are readable via
//!    `/proc/<pid>/environ` for the same user.
//! 4. `--insecure-password` — demos and tests only.

use std::io::Read;

use anyhow::{bail, Context, Result};
use clap::Args;

/// Mutually exclusive ways of supplying a password.
#[derive(Args, Debug, Clone)]
#[group(required = false, multiple = false)]
pub struct PasswordSource {
    /// Read the password from a file (trailing newline stripped).
    #[arg(long, value_name = "PATH")]
    pub password_file: Option<String>,

    /// Read the password from the named environment variable.
    #[arg(long, value_name = "VAR")]
    pub password_env: Option<String>,

    /// Read the password from standard input.
    #[arg(long)]
    pub password_stdin: bool,

    /// Pass the password directly. Visible in `ps` and shell history — for
    /// demos and tests only.
    #[arg(long, value_name = "VALUE")]
    pub insecure_password: Option<String>,
}

impl PasswordSource {
    /// Resolve to actual bytes, or explain what the user should have done.
    pub fn resolve(&self) -> Result<Vec<u8>> {
        if let Some(path) = &self.password_file {
            let raw =
                std::fs::read(path).with_context(|| format!("reading password file `{path}`"))?;
            return Ok(strip_trailing_newline(raw));
        }
        if let Some(var) = &self.password_env {
            let val = std::env::var(var)
                .with_context(|| format!("environment variable `{var}` is not set"))?;
            return Ok(val.into_bytes());
        }
        if self.password_stdin {
            let mut buf = Vec::new();
            std::io::stdin()
                .read_to_end(&mut buf)
                .context("reading password from stdin")?;
            return Ok(strip_trailing_newline(buf));
        }
        if let Some(p) = &self.insecure_password {
            eprintln!(
                "warning: --insecure-password exposes the password to every process \
                 on this machine and to your shell history. Use --password-file for \
                 anything real."
            );
            return Ok(p.clone().into_bytes());
        }
        bail!(
            "no password source given; use one of --password-file, --password-stdin, \
             --password-env or (for demos only) --insecure-password"
        )
    }
}

/// Strip a single trailing `\n` or `\r\n`.
///
/// Editors add a trailing newline; `echo` adds one. Without this, the password
/// in the file differs from the one the user typed by one invisible byte, and
/// they get "wrong password" forever with no way to see why.
fn strip_trailing_newline(mut v: Vec<u8>) -> Vec<u8> {
    if v.last() == Some(&b'\n') {
        v.pop();
        if v.last() == Some(&b'\r') {
            v.pop();
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newline_stripping_handles_both_line_endings() {
        assert_eq!(strip_trailing_newline(b"secret\n".to_vec()), b"secret");
        assert_eq!(strip_trailing_newline(b"secret\r\n".to_vec()), b"secret");
        assert_eq!(strip_trailing_newline(b"secret".to_vec()), b"secret");
        // Only ONE trailing newline is removed — a password may legitimately
        // end in a blank line, and silently eating more would be wrong.
        assert_eq!(strip_trailing_newline(b"secret\n\n".to_vec()), b"secret\n");
        assert_eq!(strip_trailing_newline(b"".to_vec()), b"");
        // Interior newlines are preserved.
        assert_eq!(strip_trailing_newline(b"a\nb".to_vec()), b"a\nb");
    }

    #[test]
    fn no_source_is_an_error_not_an_empty_password() {
        let src = PasswordSource {
            password_file: None,
            password_env: None,
            password_stdin: false,
            insecure_password: None,
        };
        assert!(
            src.resolve().is_err(),
            "must not default to an empty password"
        );
    }

    #[test]
    fn insecure_password_is_returned_verbatim() {
        let src = PasswordSource {
            password_file: None,
            password_env: None,
            password_stdin: false,
            insecure_password: Some("hunter2".into()),
        };
        assert_eq!(src.resolve().unwrap(), b"hunter2");
    }
}
