use crate::theme;
use crate::util;
use std::ffi::c_void;
use std::path::Path;

#[cfg(not(target_os = "windows"))]
use std::ffi::{CString, OsStr, c_char, c_int};
#[cfg(not(target_os = "windows"))]
use std::os::unix::ffi::OsStrExt;

pub enum ReadStatus {
    Data(usize),
    Eof,
    WouldBlock,
}

#[cfg(not(target_os = "windows"))]
pub type PtyHandle = c_int;
#[cfg(target_os = "windows")]
pub type PtyHandle = usize;

#[cfg(not(target_os = "windows"))]
#[link(name = "util")]
unsafe extern "C" {}

pub struct Pty {
    #[cfg(not(target_os = "windows"))]
    pub master: c_int,
    #[cfg(not(target_os = "windows"))]
    pub pid: libc::pid_t,
    #[cfg(target_os = "windows")]
    pub hpc: *mut c_void,
    #[cfg(target_os = "windows")]
    pub in_write: *mut c_void,
    #[cfg(target_os = "windows")]
    pub out_read: *mut c_void,
    #[cfg(target_os = "windows")]
    pub process: *mut c_void,
    #[cfg(target_os = "windows")]
    pub job: *mut c_void,
    pub closed: bool,
}

#[cfg(not(target_os = "windows"))]
fn key_matches(entry: &[u8], key: &str) -> bool {
    entry.len() > key.len() && entry.starts_with(key.as_bytes()) && entry[key.len()] == b'='
}

#[cfg(not(target_os = "windows"))]
fn path_exists(path: &str) -> bool {
    Path::new(path).exists()
}

#[cfg(target_os = "windows")]
fn find_in_path(exe: &str) -> Option<String> {
    let path = util::env_var("PATH")?;
    for dir in path.split(if cfg!(target_os = "windows") {
        ';'
    } else {
        ':'
    }) {
        if dir.is_empty() {
            continue;
        }
        let candidate = Path::new(dir).join(exe);
        if candidate.exists() {
            return candidate.to_str().map(|s| s.to_string());
        }
    }
    None
}

pub fn resolve_shell(choice: theme::Shell) -> String {
    #[cfg(target_os = "windows")]
    {
        let parent = util::env_var("COMSPEC").unwrap_or_else(|| "cmd.exe".to_string());
        return match choice {
            theme::Shell::Auto => parent,
            theme::Shell::Bash => find_in_path("bash.exe")
                .or_else(|| find_in_path("bash"))
                .unwrap_or(parent),
            theme::Shell::Zsh => find_in_path("zsh.exe")
                .or_else(|| find_in_path("zsh"))
                .unwrap_or(parent),
            theme::Shell::Fish => find_in_path("fish.exe")
                .or_else(|| find_in_path("fish"))
                .unwrap_or(parent),
            theme::Shell::Sh => find_in_path("sh.exe")
                .or_else(|| find_in_path("sh"))
                .unwrap_or(parent),
        };
    }
    #[cfg(not(target_os = "windows"))]
    {
        let parent_owned = util::env_var("SHELL")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "/bin/sh".to_string());
        let parent = parent_owned.as_str();
        let shell = match choice {
            theme::Shell::Auto => {
                if path_exists(parent) {
                    parent
                } else {
                    "/bin/sh"
                }
            }
            theme::Shell::Bash => {
                if path_exists("/bin/bash") {
                    "/bin/bash"
                } else if path_exists("/usr/bin/bash") {
                    "/usr/bin/bash"
                } else {
                    parent
                }
            }
            theme::Shell::Zsh => {
                if path_exists("/bin/zsh") {
                    "/bin/zsh"
                } else if path_exists("/usr/bin/zsh") {
                    "/usr/bin/zsh"
                } else {
                    parent
                }
            }
            theme::Shell::Fish => {
                if path_exists("/usr/bin/fish") {
                    "/usr/bin/fish"
                } else if path_exists("/bin/fish") {
                    "/bin/fish"
                } else {
                    parent
                }
            }
            theme::Shell::Sh => {
                if path_exists("/bin/sh") {
                    "/bin/sh"
                } else if path_exists("/usr/bin/sh") {
                    "/usr/bin/sh"
                } else {
                    "/bin/sh"
                }
            }
        };
        shell.to_string()
    }
}

pub fn spawn(
    cwd: &str,
    command: Option<&str>,
    rows: u64,
    cols: u64,
    choice: theme::Shell,
    control_path: &str,
) -> Result<Pty, String> {
    let shell = resolve_shell(choice);
    #[cfg(not(target_os = "windows"))]
    {
        let shell_c = CString::new(shell.as_str()).map_err(|_| "invalid shell path".to_string())?;
        let cmd_c = match command {
            Some(c) => Some(CString::new(c).map_err(|_| "invalid command".to_string())?),
            None => None,
        };
        let cwd_c = if cwd.is_empty() {
            None
        } else {
            Some(CString::new(cwd).map_err(|_| "invalid cwd".to_string())?)
        };

        let mut envs: Vec<CString> = Vec::new();
        for (k, v) in std::env::vars_os() {
            let entry = format!("{}={}", k.to_string_lossy(), v.to_string_lossy());
            let eb = k.as_bytes();
            if key_matches(entry.as_bytes(), "TERM")
                || key_matches(entry.as_bytes(), "COLORTERM")
                || key_matches(entry.as_bytes(), "SHELL")
                || key_matches(entry.as_bytes(), "CRIMSON_CONTROL_FILE")
            {
                let _ = eb;
                continue;
            }
            if let Ok(c) = CString::new(entry) {
                envs.push(c);
            }
        }
        let push_env = |envs: &mut Vec<CString>, s: String| {
            if let Ok(c) = CString::new(s) {
                envs.push(c);
            }
        };
        push_env(&mut envs, "TERM=xterm-256color".to_string());
        push_env(&mut envs, "COLORTERM=truecolor".to_string());
        push_env(&mut envs, format!("SHELL={}", shell));
        if !control_path.is_empty() {
            push_env(&mut envs, format!("CRIMSON_CONTROL_FILE={}", control_path));
        }
        let _ = OsStr::new("");
        let mut envp: Vec<*const c_char> = envs.iter().map(|c| c.as_ptr()).collect();
        envp.push(std::ptr::null());

        let mut argv: Vec<*const c_char> = vec![shell_c.as_ptr()];
        if let Some(c) = &cmd_c {
            let dash_c = CString::new("-c").unwrap();
            argv.push(dash_c.as_ptr());
            argv.push(c.as_ptr());
            // Keep dash_c alive until after fork/exec.
            let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
            ws.ws_row = rows.min(65535) as u16;
            ws.ws_col = cols.min(65535) as u16;
            let mut master: c_int = 0;
            #[cfg(target_os = "macos")]
            let pid = unsafe {
                libc::forkpty(
                    &mut master,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    &mut ws,
                )
            };
            #[cfg(not(target_os = "macos"))]
            #[cfg(target_os = "macos")]
            let pid = unsafe {
                libc::forkpty(
                    &mut master,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    &mut ws,
                )
            };
            #[cfg(not(target_os = "macos"))]
            let pid = unsafe {
                libc::forkpty(&mut master, std::ptr::null_mut(), std::ptr::null_mut(), &ws)
            };
            if pid < 0 {
                return Err("forkpty failed".to_string());
            }
            if pid == 0 {
                if let Some(cwd_c) = &cwd_c {
                    unsafe {
                        libc::chdir(cwd_c.as_ptr());
                    }
                }
                argv.push(std::ptr::null());
                unsafe {
                    libc::execve(shell_c.as_ptr(), argv.as_ptr(), envp.as_ptr());
                    libc::_exit(127);
                }
            }
            let flags = unsafe { libc::fcntl(master, libc::F_GETFL, 0) };
            unsafe {
                libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);
            }
            return Ok(Pty {
                master,
                pid,
                closed: false,
            });
        }
        let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
        ws.ws_row = rows.min(65535) as u16;
        ws.ws_col = cols.min(65535) as u16;
        let mut master: c_int = 0;
        #[cfg(target_os = "macos")]
        let pid = unsafe {
            libc::forkpty(
                &mut master,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut ws,
            )
        };
        #[cfg(not(target_os = "macos"))]
        let pid =
            unsafe { libc::forkpty(&mut master, std::ptr::null_mut(), std::ptr::null_mut(), &ws) };
        if pid < 0 {
            return Err("forkpty failed".to_string());
        }
        if pid == 0 {
            if let Some(cwd_c) = &cwd_c {
                unsafe {
                    libc::chdir(cwd_c.as_ptr());
                }
            }
            argv.push(std::ptr::null());
            unsafe {
                libc::execve(shell_c.as_ptr(), argv.as_ptr(), envp.as_ptr());
                libc::_exit(127);
            }
        }
        let flags = unsafe { libc::fcntl(master, libc::F_GETFL, 0) };
        unsafe {
            libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);
        }
        Ok(Pty {
            master,
            pid,
            closed: false,
        })
    }
    #[cfg(target_os = "windows")]
    {
        win_conpty::spawn(&shell, cwd, command, rows, cols, control_path)
    }
}

impl Pty {
    pub fn handle(&self) -> PtyHandle {
        #[cfg(not(target_os = "windows"))]
        {
            self.master
        }
        #[cfg(target_os = "windows")]
        {
            self.out_read as usize
        }
    }

    pub fn write(&mut self, bytes: &[u8]) {
        if self.closed || bytes.is_empty() {
            return;
        }
        #[cfg(not(target_os = "windows"))]
        {
            let mut off = 0usize;
            let mut spins = 0u32;
            while off < bytes.len() && spins < 400 {
                let n = unsafe {
                    libc::write(
                        self.master,
                        bytes[off..].as_ptr() as *const c_void,
                        bytes.len() - off,
                    )
                };
                if n > 0 {
                    off += n as usize;
                    spins = 0;
                    continue;
                }
                let err = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
                if err == libc::EINTR {
                    continue;
                }
                if err == libc::EAGAIN || err == libc::EWOULDBLOCK {
                    let mut pfd = libc::pollfd {
                        fd: self.master,
                        events: libc::POLLOUT,
                        revents: 0,
                    };
                    unsafe {
                        libc::poll(&mut pfd, 1, 20);
                    }
                    spins += 1;
                    continue;
                }
                break;
            }
        }
        #[cfg(target_os = "windows")]
        {
            win_conpty::write(self.in_write, bytes);
        }
    }

    pub fn resize(&mut self, rows: u64, cols: u64) {
        if self.closed {
            return;
        }
        #[cfg(not(target_os = "windows"))]
        {
            let ws = libc::winsize {
                ws_row: rows.min(65535) as u16,
                ws_col: cols.min(65535) as u16,
                ws_xpixel: 0,
                ws_ypixel: 0,
            };
            unsafe {
                libc::ioctl(self.master, libc::TIOCSWINSZ, &ws);
            }
        }
        #[cfg(target_os = "windows")]
        {
            win_conpty::resize(self.hpc, rows, cols);
        }
    }

    pub fn close(&mut self) {
        if self.closed {
            return;
        }
        self.closed = true;
        #[cfg(not(target_os = "windows"))]
        {
            unsafe {
                libc::kill(self.pid, libc::SIGHUP);
                libc::close(self.master);
                libc::kill(self.pid, libc::SIGTERM);
                let mut status: c_int = 0;
                for _ in 0..20 {
                    let r = libc::waitpid(self.pid, &mut status, libc::WNOHANG);
                    if r == self.pid || r < 0 {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                libc::kill(self.pid, libc::SIGKILL);
                libc::waitpid(self.pid, &mut status, 0);
            }
        }
        #[cfg(target_os = "windows")]
        {
            win_conpty::close(self);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn wait_readable(handle: PtyHandle, timeout_ms: i32) -> bool {
    let mut pfd = libc::pollfd {
        fd: handle,
        events: libc::POLLIN,
        revents: 0,
    };
    let r = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
    r > 0 && (pfd.revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR)) != 0
}

#[cfg(not(target_os = "windows"))]
pub fn read_nonblock(handle: PtyHandle, buf: &mut [u8]) -> ReadStatus {
    loop {
        let n = unsafe { libc::read(handle, buf.as_mut_ptr() as *mut c_void, buf.len()) };
        if n > 0 {
            return ReadStatus::Data(n as usize);
        }
        if n == 0 {
            return ReadStatus::Eof;
        }
        let err = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
        if err == libc::EINTR {
            continue;
        }
        if err == libc::EAGAIN || err == libc::EWOULDBLOCK {
            return ReadStatus::WouldBlock;
        }
        return ReadStatus::Eof;
    }
}

#[cfg(not(target_os = "windows"))]
pub fn read_with_timeout(handle: PtyHandle, buf: &mut [u8], timeout_ms: i32) -> ReadStatus {
    if !wait_readable(handle, timeout_ms) {
        return ReadStatus::WouldBlock;
    }
    read_nonblock(handle, buf)
}

#[cfg(not(target_os = "windows"))]
pub fn wait_handle_pid(pid: libc::pid_t) -> libc::pid_t {
    pid
}

#[cfg(target_os = "windows")]
pub mod win_conpty {
    #![allow(non_snake_case)]
    use super::Pty;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};

    type HANDLE = *mut c_void;
    const INVALID_HANDLE_VALUE: HANDLE = -1isize as HANDLE;
    const PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE: usize = 0x0002_0016;
    const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x0008_0000;
    const CREATE_SUSPENDED: u32 = 0x0000_0004;
    const CREATE_UNICODE_ENVIRONMENT: u32 = 0x0000_0400;
    const STARTF_USESTDHANDLES: u32 = 0x0000_0100;
    const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
    const JOB_EXTENDED_LIMIT_INFO: u32 = 9;

    #[repr(C)]
    struct ProcessInformation {
        h_process: HANDLE,
        h_thread: HANDLE,
        process_id: u32,
        thread_id: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreatePipe(
            read: *mut HANDLE,
            write: *mut HANDLE,
            attrs: *const c_void,
            size: u32,
        ) -> i32;
        fn CreatePseudoConsole(
            size: u32,
            input: HANDLE,
            output: HANDLE,
            flags: u32,
            out: *mut HANDLE,
        ) -> i32;
        fn ResizePseudoConsole(hpc: HANDLE, size: u32) -> i32;
        fn ClosePseudoConsole(hpc: HANDLE);
        fn InitializeProcThreadAttributeList(
            list: *mut c_void,
            count: u32,
            flags: u32,
            size: *mut usize,
        ) -> i32;
        fn UpdateProcThreadAttribute(
            list: *mut c_void,
            flags: u32,
            attr: usize,
            val: *const c_void,
            cb: usize,
            prev: *mut c_void,
            ret: *mut usize,
        ) -> i32;
        fn DeleteProcThreadAttributeList(list: *mut c_void);
        fn CreateJobObjectW(attrs: *const c_void, name: *const u16) -> HANDLE;
        fn SetInformationJobObject(job: HANDLE, class: u32, info: *const c_void, len: u32) -> i32;
        fn AssignProcessToJobObject(job: HANDLE, process: HANDLE) -> i32;
        fn TerminateJobObject(job: HANDLE, code: u32) -> i32;
        fn CreateProcessW(
            app: *const u16,
            cmd: *mut u16,
            pa: *const c_void,
            ta: *const c_void,
            inherit: i32,
            flags: u32,
            env: *const c_void,
            cwd: *const u16,
            si: *const c_void,
            pi: *mut ProcessInformation,
        ) -> i32;
        fn ResumeThread(thread: HANDLE) -> u32;
        fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
        fn GetExitCodeProcess(h: HANDLE, code: *mut u32) -> i32;
        fn TerminateProcess(h: HANDLE, code: u32) -> i32;
        fn ReadFile(h: HANDLE, buf: *mut c_void, n: u32, out: *mut u32, ov: *mut c_void) -> i32;
        fn WriteFile(h: HANDLE, buf: *const c_void, n: u32, out: *mut u32, ov: *mut c_void) -> i32;
        fn PeekNamedPipe(
            h: HANDLE,
            buf: *mut c_void,
            n: u32,
            read: *mut u32,
            avail: *mut u32,
            left: *mut u32,
        ) -> i32;
        fn CloseHandle(h: HANDLE) -> i32;
        fn GetLastError() -> u32;
        fn SetHandleInformation(h: HANDLE, mask: u32, flags: u32) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    fn pack_coord(rows: u64, cols: u64) -> u32 {
        let c = cols.min(32767) as u16 as u32;
        let r = rows.min(32767) as u16 as u32;
        c | (r << 16)
    }

    pub fn spawn(
        shell: &str,
        cwd: &str,
        command: Option<&str>,
        rows: u64,
        cols: u64,
        control_path: &str,
    ) -> Result<Pty, String> {
        unsafe {
            let mut in_r: HANDLE = null_mut();
            let mut in_w: HANDLE = null_mut();
            let mut out_r: HANDLE = null_mut();
            let mut out_w: HANDLE = null_mut();
            if CreatePipe(&mut in_r, &mut in_w, null(), 0) == 0 {
                return Err("CreatePipe input failed".into());
            }
            if CreatePipe(&mut out_r, &mut out_w, null(), 0) == 0 {
                return Err("CreatePipe output failed".into());
            }
            let _ = SetHandleInformation(in_w, 1, 0);
            let _ = SetHandleInformation(out_r, 1, 0);
            let mut hpc: HANDLE = null_mut();
            let hr = CreatePseudoConsole(pack_coord(rows, cols), in_r, out_w, 0, &mut hpc);
            CloseHandle(in_r);
            CloseHandle(out_w);
            if hr < 0 || hpc.is_null() {
                return Err("CreatePseudoConsole failed".into());
            }

            let mut attr_size: usize = 0;
            InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut attr_size);
            if attr_size == 0 {
                return Err("InitializeProcThreadAttributeList sizing failed".into());
            }
            let words =
                (attr_size + std::mem::size_of::<usize>() - 1) / std::mem::size_of::<usize>();
            let mut attr_list = vec![0usize; words];
            let attr_ptr = attr_list.as_mut_ptr() as *mut c_void;
            if InitializeProcThreadAttributeList(attr_ptr, 1, 0, &mut attr_size) == 0 {
                return Err("InitializeProcThreadAttributeList failed".into());
            }
            if UpdateProcThreadAttribute(
                attr_ptr,
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE,
                hpc as *const c_void,
                std::mem::size_of::<HANDLE>(),
                null_mut(),
                null_mut(),
            ) == 0
            {
                DeleteProcThreadAttributeList(attr_ptr);
                return Err("UpdateProcThreadAttribute failed".into());
            }

            let job = CreateJobObjectW(null(), null());
            if !job.is_null() && job != INVALID_HANDLE_VALUE {
                let mut info = [0u64; 18];
                info[2] = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE as u64;
                let _ = SetInformationJobObject(
                    job,
                    JOB_EXTENDED_LIMIT_INFO,
                    info.as_ptr() as *const c_void,
                    144,
                );
            }

            let app = wide(shell);
            let mut cmd_text = format!("\"{}\"", shell);
            if let Some(c) = command {
                cmd_text.push_str(" -c \"");
                cmd_text.push_str(&c.replace('"', "\\\""));
                cmd_text.push('"');
            }
            let mut cmd: Vec<u16> = cmd_text.encode_utf16().chain(std::iter::once(0)).collect();
            let cwd_w = if cwd.is_empty() {
                Vec::new()
            } else {
                wide(cwd)
            };

            let mut envpairs: Vec<(String, String)> = std::env::vars()
                .filter(|(k, _)| {
                    !(k.eq_ignore_ascii_case("TERM")
                        || k.eq_ignore_ascii_case("COLORTERM")
                        || k.eq_ignore_ascii_case("SHELL")
                        || k.eq_ignore_ascii_case("CRIMSON_CONTROL_FILE"))
                })
                .collect();
            envpairs.push(("TERM".into(), "xterm-256color".into()));
            envpairs.push(("COLORTERM".into(), "truecolor".into()));
            envpairs.push(("SHELL".into(), shell.to_string()));
            if !control_path.is_empty() {
                envpairs.push(("CRIMSON_CONTROL_FILE".into(), control_path.to_string()));
            }
            envpairs.sort_by(|a, b| a.0.to_ascii_uppercase().cmp(&b.0.to_ascii_uppercase()));
            let mut env_block: Vec<u16> = Vec::new();
            for (k, v) in envpairs {
                env_block.extend(format!("{}={}", k, v).encode_utf16());
                env_block.push(0);
            }
            env_block.push(0);

            let mut si = [0u64; 14];
            si[0] = 112;
            si[7] = (STARTF_USESTDHANDLES as u64) << 32;
            si[13] = attr_ptr as u64;
            let mut pi = ProcessInformation {
                h_process: null_mut(),
                h_thread: null_mut(),
                process_id: 0,
                thread_id: 0,
            };
            let flags =
                EXTENDED_STARTUPINFO_PRESENT | CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT;
            let created = CreateProcessW(
                app.as_ptr(),
                cmd.as_mut_ptr(),
                null(),
                null(),
                0,
                flags,
                env_block.as_ptr() as *const c_void,
                if cwd_w.is_empty() {
                    null()
                } else {
                    cwd_w.as_ptr()
                },
                si.as_ptr() as *const c_void,
                &mut pi,
            );
            DeleteProcThreadAttributeList(attr_ptr);
            if created == 0 {
                let e = GetLastError();
                return Err(format!("CreateProcessW failed ({})", e));
            }
            if !job.is_null() && job != INVALID_HANDLE_VALUE {
                let _ = AssignProcessToJobObject(job, pi.h_process);
            }
            ResumeThread(pi.h_thread);
            CloseHandle(pi.h_thread);
            Ok(Pty {
                hpc,
                in_write: in_w,
                out_read: out_r,
                process: pi.h_process,
                job,
                closed: false,
            })
        }
    }

    pub fn write(handle: HANDLE, bytes: &[u8]) {
        if handle.is_null() {
            return;
        }
        let mut off = 0usize;
        while off < bytes.len() {
            let n = (bytes.len() - off).min(65536);
            let mut wrote = 0u32;
            let ok = unsafe {
                WriteFile(
                    handle,
                    bytes[off..].as_ptr() as *const c_void,
                    n as u32,
                    &mut wrote,
                    null_mut(),
                )
            };
            if ok == 0 || wrote == 0 {
                break;
            }
            off += wrote as usize;
        }
    }

    pub fn resize(hpc: HANDLE, rows: u64, cols: u64) {
        if hpc.is_null() {
            return;
        }
        unsafe {
            ResizePseudoConsole(hpc, pack_coord(rows, cols));
        }
    }

    pub fn close(p: &mut Pty) {
        unsafe {
            if !p.job.is_null() {
                let _ = TerminateJobObject(p.job, 1);
            }
            if !p.out_read.is_null() {
                CloseHandle(p.out_read);
                p.out_read = null_mut();
            }
            if !p.in_write.is_null() {
                CloseHandle(p.in_write);
                p.in_write = null_mut();
            }
            if !p.hpc.is_null() {
                ClosePseudoConsole(p.hpc);
                p.hpc = null_mut();
            }
            if !p.job.is_null() {
                CloseHandle(p.job);
                p.job = null_mut();
            }
            if !p.process.is_null() {
                let _ = TerminateProcess(p.process, 1);
                CloseHandle(p.process);
                p.process = null_mut();
            }
        }
    }

    pub unsafe fn PeekAvailable(handle: HANDLE, avail: &mut u32) -> bool {
        unsafe { PeekNamedPipe(handle, null_mut(), 0, null_mut(), avail, null_mut()) != 0 }
    }

    pub unsafe fn ReadNow(handle: HANDLE, buf: *mut u8, n: u32, got: &mut u32) -> bool {
        unsafe { ReadFile(handle, buf as *mut c_void, n, got, null_mut()) != 0 }
    }

    pub fn process_exited(process: HANDLE) -> bool {
        if process.is_null() {
            return true;
        }
        unsafe {
            let r = WaitForSingleObject(process, 0);
            if r != 0 {
                return false;
            }
            let mut code = 0u32;
            let _ = GetExitCodeProcess(process, &mut code);
            code != 259 // STILL_ACTIVE
        }
    }
}

#[cfg(target_os = "windows")]
pub fn wait_readable(handle: PtyHandle, timeout_ms: i32) -> bool {
    let deadline =
        std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(0) as u64);
    loop {
        let mut avail = 0u32;
        let ok = unsafe { win_conpty::PeekAvailable(handle as *mut c_void, &mut avail) };
        if ok && avail > 0 {
            return true;
        }
        if !ok {
            return true;
        }
        if std::time::Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

#[cfg(target_os = "windows")]
pub fn read_nonblock(handle: PtyHandle, buf: &mut [u8]) -> ReadStatus {
    let mut avail = 0u32;
    if !unsafe { win_conpty::PeekAvailable(handle as *mut c_void, &mut avail) } {
        return ReadStatus::Eof;
    }
    if avail == 0 {
        return ReadStatus::WouldBlock;
    }
    let n = avail.min(buf.len() as u32);
    let mut got = 0u32;
    if !unsafe { win_conpty::ReadNow(handle as *mut c_void, buf.as_mut_ptr(), n, &mut got) } {
        return ReadStatus::Eof;
    }
    if got == 0 {
        ReadStatus::WouldBlock
    } else {
        ReadStatus::Data(got as usize)
    }
}

#[cfg(target_os = "windows")]
pub fn read_with_timeout(handle: PtyHandle, buf: &mut [u8], timeout_ms: i32) -> ReadStatus {
    if !wait_readable(handle, timeout_ms) {
        return ReadStatus::WouldBlock;
    }
    read_nonblock(handle, buf)
}
