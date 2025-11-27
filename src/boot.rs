// axorigin/src/boot.rs
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.boot")]
pub unsafe extern "C" fn _start() -> ! {
    core::arch::asm!(
        "lea rsi, [_ebss]",
        "cmp rsi, rdi",
        "jbe 2f",

        "2:",
        "mov qword ptr [rdi], 0",
        "add rdi, 8",
        "cmp rdi, rsi",
        "jb 2b",
        
        "3:",
        "lea rsp, [boot_stack_top]",
        "lea rax, [{rust_entry}]",
        "jmp rax",

        rust_entry = sym super::rust_entry,
        options(noreturn)
    );
}
