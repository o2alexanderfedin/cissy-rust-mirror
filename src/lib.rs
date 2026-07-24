#![feature(c_variadic)]
#![allow(unused_imports, dead_code)]

mod src;
use crate::src::cissy::__main_inner;
use crate::src::range_h::RangeElement;

pub(crate) type DarwinSizeT = u64;

#[unsafe(no_mangle)]
pub extern "C" fn main(argc: i32, argv: *const *mut i8) -> i32 {
    let __r: Result<(), i32> = __main_inner(argc, argv);
    if __r.is_ok() { return 0; }
    return __r.unwrap_err();
}

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct SFILE {
    pub(crate) _opaque: [u8; 0],
}

pub(crate) type FILE = SFILE;

extern "C" {
    fn __transpiler_isa(child: i32, ancestor: i32)
    -> bool;
    fn range_list_to_string(buf: *mut i8, bufsize: u32,
    start_of_list_1: *mut RangeElement)
    -> *mut i8;
    fn fprintf(_: *mut FILE, _: *const i8, ...)
    -> i32;
    fn vfprintf(_: *mut FILE, _: *const i8, _: *mut i8)
    -> i32;
    fn strlen(__s: *const i8)
    -> u64;
    fn exit(_: i32)
    -> ();
    fn printf(_: *const i8, ...)
    -> i32;
    fn malloc(__size: u64)
    -> *mut ();
    fn free(_: *mut ())
    -> ();
    fn __builtin_object_size(_: *const (), _: i32)
    -> u64;
    fn __builtin___strncpy_chk(_: *mut i8, _: *const i8, _: u64, _: u64)
    -> *mut i8;
    fn __builtin___memcpy_chk(_: *mut (), _: *const (), _: u64, _: u64)
    -> *mut ();
    fn __assert_rtn(_: *const i8, _: *const i8, _: i32, _: *const i8)
    -> ();
    fn __builtin___snprintf_chk(_: *mut i8, _: u64, _: i32, _: u64,
    _: *const i8, ...)
    -> i32;
    fn __builtin___memset_chk(_: *mut (), _: i32, _: u64, _: u64)
    -> *mut ();
    fn atoi(_: *const i8)
    -> i32;
    static mut __stderrp: *mut FILE;
    static mut __stdoutp: *mut FILE;
    fn __builtin_va_start(_: &mut *mut i8, ...)
    -> ();
    fn __builtin_va_end(_: &mut *mut i8)
    -> ();
    fn __builtin_expect(_: i64, _: i64)
    -> i64;
}
