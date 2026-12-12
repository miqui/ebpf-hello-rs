//! Items shared between the eBPF program and the userspace loader.
#![no_std]

/// Tracepoint category the program attaches to.
pub const TP_CATEGORY: &str = "syscalls";
/// Tracepoint name the program attaches to.
pub const TP_NAME: &str = "sys_enter_execve";
