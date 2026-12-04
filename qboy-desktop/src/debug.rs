use std::{collections::VecDeque, fmt::Display, fs::File};

use qboy_core::cpu::registers::Registers;

const TRACE_BUF_LEN: usize = 50;

pub struct Trace {
    pub opcode: u8,           // byte at PC
    pub post_opcode: [u8; 4], // next 4 bytes after PC
    pub regs: Registers,
}

pub enum DebugLogLevel {
    Info,
    Warn,
    Error,
}

impl Display for DebugLogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DebugLogLevel::Info => write!(f, "INFO"),
            DebugLogLevel::Warn => write!(f, "WARN"),
            DebugLogLevel::Error => write!(f, "ERROR"),
        }
    }
}

pub struct DebugLog {
    pub level: DebugLogLevel,
    pub message: String,
}

impl Display for DebugLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]: {}", self.level, self.message)
    }
}

#[derive(Default)]
pub struct DebugState {
    pub running: bool,
    pub trace_buff: VecDeque<Trace>,
    pub logs: Vec<DebugLog>,
    pub log_stdout: bool,
}

impl DebugState {
    pub fn log(&mut self, level: DebugLogLevel, message: String) {
        self.logs.push(DebugLog { level, message });
    }

    pub fn trace(&mut self, trace: Trace) {
        self.trace_buff.push_front(trace);
        if self.trace_buff.len() > TRACE_BUF_LEN {
            self.trace_buff.pop_back();
        }
    }
}
