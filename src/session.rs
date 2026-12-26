use crate::util;
use std::fs;
use std::path::PathBuf;

#[derive(Default, Debug, Clone)]
pub struct Session {
    pub tabs: Vec<String>,
    pub active: u64,
}

pub fn path() -> Option<PathBuf> {
    if let Some(v) = util::env_var("CRIMSON_SESSION") {
        let t = v.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t));
        }
    }
    if let Some(x) = util::env_var("XDG_STATE_HOME") {
        let t = x.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t).join("crimson/session"));
        }
    }
    if let Some(h) = util::env_var("HOME") {
        let t = h.trim();
        if !t.is_empty() {
            return Some(PathBuf::from(t).join(".local/state/crimson/session"));
        }
    }
    None
}

impl Session {
    pub fn parse(text: &str) -> Session {
        let mut s = Session::default();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(v) = line.strip_prefix("active=") {
                if let Ok(n) = v.trim().parse::<u64>() {
                    s.active = n;
                }
            } else if let Some(v) = line.strip_prefix("tab=") {
                let p = v.trim();
                if !p.is_empty() && s.tabs.len() < 8 {
                    s.tabs.push(p.to_string());
                }
            }
        }
        if !s.tabs.is_empty() && s.active >= s.tabs.len() as u64 {
            s.active = s.tabs.len() as u64 - 1;
        }
        s
    }

    pub fn serialize(&self) -> String {
        let mut out = format!("active={}\n", self.active);
        for t in &self.tabs {
            out.push_str(&format!("tab={}\n", t.trim()));
        }
        out
    }

    pub fn load() -> Session {
        let Some(p) = path() else {
            return Session::default();
        };
        match fs::read_to_string(p) {
            Ok(txt) => Session::parse(&txt),
            Err(_) => Session::default(),
        }
    }

    pub fn save(&self) -> bool {
        let Some(p) = path() else { return false };
        util::write_file(&p, self.serialize().as_bytes())
    }
}
