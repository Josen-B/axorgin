#![no_std]
#![no_main]

mod lang_items;
mod boot;
mod console;


#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_entry(_cpu_id: usize, _boot_info: usize) {
    let version = 1;
    console::write_bytes(b"\nHello, ArceOS!\n");
    ax_println!("\nHello, ArceOS!");
    ax_println!("version: [{}]", version);
}