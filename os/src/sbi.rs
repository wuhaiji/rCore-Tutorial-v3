#[inline]
fn check_legacy_error(error: usize, op: &str) {
    if error != 0 {
        panic!("SBI legacy {} failed, error code = {}", op, error);
    }
}

pub fn console_putchar(c: usize) {
    #[allow(deprecated)]
    let error = sbi_rt::legacy::console_putchar(c);
    check_legacy_error(error, "console_putchar");
}

pub fn shutdown(failure: bool) -> ! {
    use sbi_rt::{system_reset, NoReason, Shutdown, SystemFailure};
    let ret = if failure {
        system_reset(Shutdown, SystemFailure)
    } else {
        system_reset(Shutdown, NoReason)
    };
    panic!(
        "SBI system_reset returned unexpectedly: error={}, value={}",
        ret.error,
        ret.value
    );
}
