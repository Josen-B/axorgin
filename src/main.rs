#![no_std]
#![no_main]

mod lang_items;

#[unsafe(no_mangle)]
#[unsafe(link_section = ".text.boot")]
unsafe extern "C" fn _start() -> ! {
    unsafe {
        core::arch::asm!(
            "mov rsp, 0x200000",   // Intel 语法：目的 ← 源
            "call {main}",
            "2:",
            "hlt",
            "jmp 2b",
            main = sym rust_main,
            options(noreturn)
        );
    }
}

fn rust_main() -> ! {
    loop {
        unsafe { core::arch::asm!("hlt") } // 空闲等待中断
    }
}