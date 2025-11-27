use core::fmt::{Error, Write};

const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;
static mut VGA_POS: usize = 0;

pub fn putchar(c: u8) {
    unsafe {
        // 每个字符占 2 字节：字符 + 属性
        let offset = VGA_POS * 2;

        VGA_BUFFER.add(offset).write(c);
        VGA_BUFFER.add(offset + 1).write(0x07); // 白字黑底

        VGA_POS += 1;

        // 防止越界，满屏后简单清屏
        if VGA_POS >= 80 * 25 {
            clear();
            VGA_POS = 0;
        }
    }
}

pub fn write_bytes(bytes: &[u8]) {
    for c in bytes {
        putchar(*c);
    }
}

unsafe fn clear() {
    for i in 0..(80 * 25) {
        let off = i * 2;
        VGA_BUFFER.add(off).write(b' ');
        VGA_BUFFER.add(off + 1).write(0x07);
    }
}

struct Console;

impl Write for Console {
    fn write_str(&mut self, s: &str) -> Result<(), Error> {
        write_bytes(s.as_bytes());
        Ok(())
    }
}

pub fn __print_impl(args: core::fmt::Arguments) {
    Console.write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! ax_print {
    ($($arg:tt)*) => {
        $crate::console::__print_impl(format_args!($($arg)*));
    }
}

#[macro_export]
macro_rules! ax_println {
    () => { $crate::print!("\n") };
    ($($arg:tt)*) => {
        $crate::console::__print_impl(format_args!("{}\n", format_args!($($arg)*)));
    }
}
