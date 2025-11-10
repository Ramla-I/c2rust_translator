use ::libc;
extern "C" {
    fn printf(_: *const libc::c_char, _: ...) -> libc::c_int;
    fn strtol(
        _: *const libc::c_char,
        _: *mut *mut libc::c_char,
        _: libc::c_int,
    ) -> libc::c_long;
}
#[no_mangle]
pub unsafe extern "C" fn static_alias(mut outer: *mut libc::c_int) -> *mut libc::c_int {
    static mut inner: libc::c_int = 1 as libc::c_int;
    if *outer >= inner {
        inner += *outer;
        return &mut inner;
    } else {
        *outer += inner;
        return outer;
    };
}
unsafe fn main_0(
    mut argc: libc::c_int,
    mut argv: *mut *mut libc::c_char,
) -> libc::c_int {
    if argc != 3 as libc::c_int {
        printf(
            b"Error: should only be two (integer) arguments!\n\0" as *const u8
                as *const libc::c_char,
        );
        return 1 as libc::c_int;
    }
    let mut end: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut initial_value: libc::c_int = strtol(
        *argv.offset(1 as libc::c_int as isize),
        &mut end,
        10 as libc::c_int,
    ) as libc::c_int;
    if end == *argv.offset(1 as libc::c_int as isize) {
        printf(
            b"Error: first argument must be an integer!\n\0" as *const u8
                as *const libc::c_char,
        );
        return 1 as libc::c_int;
    }
    let mut iterations: libc::c_int = strtol(
        *argv.offset(2 as libc::c_int as isize),
        &mut end,
        10 as libc::c_int,
    ) as libc::c_int;
    if end == *argv.offset(2 as libc::c_int as isize) {
        printf(
            b"Error: second argument must be an integer!\n\0" as *const u8
                as *const libc::c_char,
        );
        return 1 as libc::c_int;
    }
    let mut running_sum: *mut libc::c_int = &mut initial_value;
    let mut i: libc::c_int = 0 as libc::c_int;
    while i < iterations {
        running_sum = static_alias(running_sum);
        printf(b"%d\n\0" as *const u8 as *const libc::c_char, *running_sum);
        i += 1;
        i;
    }
    return 0 as libc::c_int;
}
pub fn main() {
    let mut args: Vec::<*mut libc::c_char> = Vec::new();
    for arg in ::std::env::args_os() {
        args.push(
            (::std::ffi::CString::new(
                ::std::os::unix::ffi::OsStrExt::as_bytes(arg.as_os_str()),
            ))
                .unwrap()
                .into_raw(),
        );
    }
    args.push(::std::ptr::null_mut());
    unsafe {
        ::std::process::exit(
            main_0(
                (args.len() - 1) as libc::c_int,
                args.as_mut_ptr() as *mut *mut libc::c_char,
            ) as i32,
        )
    }
}
