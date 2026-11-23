pub struct RegisterState {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    pub rsp: u64,
    pub rbp: u64,
    pub rip: u64,
    pub flags: u64,
}

impl RegisterState {
    pub fn capture() -> Self {
        let mut regs: RegisterState = RegisterState {
            rax: 0, rbx: 0, rcx: 0, rdx: 0, rsi: 0, rdi: 0,
            r8: 0, r9: 0, r10: 0, r11: 0, r12: 0, r13: 0,
            r14: 0, r15: 0, rsp: 0, rbp: 0, rip: 0, flags: 0,
        };

        unsafe {
            core::arch::asm!(
                "mov rax, {}", out(reg) regs.rax,
                "mov rbx, {}", out(reg) regs.rbx,
                "mov rcx, {}", out(reg) regs.rcx,
                "mov rdx, {}", out(reg) regs.rdx,
                "mov rsi, {}", out(reg) regs.rsi,
                "mov rdi, {}", out(reg) regs.rdi,
                "mov r8, {}", out(reg) regs.r8,
                "mov r9, {}", out(reg) regs.r9,
                "mov r10, {}", out(reg) regs.r10,
                "mov r11, {}", out(reg) regs.r11,
                "mov r12, {}", out(reg) regs.r12,
                "mov r13, {}", out(reg) regs.r13,
                "mov r14, {}", out(reg) regs.r14,
                "mov r15, {}", out(reg) regs.r15,
                "mov rsp, {}", out(reg) regs.rsp,
                "mov rbp, {}", out(reg) regs.rbp,
                "mov rip, {}", out(reg) regs.rip,
                "pushfq",
                "pop rdx", // Save flags into rdx
                "mov flags, {}", out(reg) regs.flags,
                in(reg) rax, in(reg) rbx, in(reg) rcx, in(reg) rdx,
                in(reg) rsi, in(reg) rdi, in(reg) r8, in(reg) r9,
                in(reg) r10, in(reg) r11, in(reg) r12, in(reg) r13,
                in(reg) r14, in(reg) r15, in(reg) rsp, in(reg) rbp,
                in(reg) rip
            );
        }
        regs
    }

    pub fn dump(&self) {
        // Placeholder for printing register states
    }
}

#[no_mangle]
pub extern "C" fn software_breakpoint() {
    // Trigger INT 3
    unsafe {
        core::arch::asm!("int3");
    }
}
