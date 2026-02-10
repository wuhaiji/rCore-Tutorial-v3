#![no_std]
#![no_main]

mod lang_items;
mod sbi;

use core::arch::global_asm;
global_asm!(include_str!("entry.asm"));

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    loop {}
}

fn clear_bss() {
  unsafe extern "C" {
      static sbss: *mut u8;
      static ebss: *mut u8;
  }
  unsafe {
      let start = &raw const sbss as usize;
      let end = core::ptr::addr_of!(ebss) as usize;
      for a in start..end {
          (a as *mut u8).write_volatile(0);
      }
  }
}

