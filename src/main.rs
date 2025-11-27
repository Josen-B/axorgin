#![no_std]
#![no_main]
#![feature(asm_const)]

mod lang_items;
mod boot;


#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_entry(_cpu_id: usize, _boot_info: usize) {
    core::arch::asm!(
        "hlt",
        options(noreturn)
    )
}