use super::*;
use crate::src::csvline_h::Csvfield;
use crate::{
    __builtin___strncpy_chk, __builtin_object_size, exit, fprintf, free, malloc, strlen, FILE,
};

static str_mem_pad: i32 = 10 as i32;

pub(crate) extern "C" fn csvfield_create() -> *mut Csvfield {
    let p_field: *mut Csvfield =
        unsafe { malloc(core::mem::size_of::<Csvfield>() as u64) } as *mut Csvfield;
    if p_field as *mut () == 0 as *mut () {
        eprintln!("csvfield_create: malloc error");
        unsafe { exit(-1) };
    }
    unsafe { (*p_field).len = str_mem_pad as u64 };
    unsafe { (*p_field).data = unsafe { malloc(unsafe { (*p_field).len }) } as *mut i8 };
    if unsafe { (*p_field).data } as *mut () == 0 as *mut () {
        eprintln!("csvfield_create: malloc error");
        unsafe { exit(-1) };
    }
    return p_field;
}

pub(crate) extern "C" fn csvfield_reset(p_field: &mut Csvfield) -> () {
    (*p_field).data = '\u{0}' as i32 as *mut i8;
}

pub(crate) extern "C" fn csvfield_set(
    p_field: &mut Csvfield,
    buf: *const i8,
    offset: i32,
    buflen: i32,
) -> () {
    if (buflen + 1) as u64 > (*p_field).len {
        if (*p_field).data as *mut () != 0 as *mut () {
            unsafe { free((*p_field).data as *mut ()) };
        }
        (*p_field).len = (buflen + 1 + str_mem_pad as i32) as u64;
        (*p_field).data = unsafe { malloc((*p_field).len) } as *mut i8;
        if (*p_field).data as *mut () == 0 as *mut () {
            eprintln!("csv_setCsvfield: malloc error");
            unsafe { exit(-1) };
        }
    }
    unsafe {
        __builtin___strncpy_chk(
            (*p_field).data,
            unsafe { &*buf.offset(offset as isize) },
            buflen as u64,
            unsafe {
                __builtin_object_size((*p_field).data as *const (), if 2 > 1 { 1 } else { 0 })
            },
        )
    };
    unsafe { *(*p_field).data.offset(buflen as isize) = '\u{0}' as i32 as i8 };
}

pub(crate) extern "C" fn csvfield_append(
    p_field: &mut Csvfield,
    buf: *const i8,
    offset: i32,
    buflen: i32,
) -> () {
    let origflen: i32 = if !((*p_field).data).is_null() {
        unsafe { strlen((*p_field).data as *const i8) }
    } else {
        0 as u64
    } as i32;
    if (origflen + buflen + 1) as u64 > (*p_field).len {
        let tmp: *mut i8 = (*p_field).data;
        (*p_field).len = (*p_field)
            .len
            .wrapping_add(buflen as u64)
            .wrapping_add(str_mem_pad as u64);
        (*p_field).data = unsafe { malloc((*p_field).len) } as *mut i8;
        if (*p_field).data as *mut () == 0 as *mut () {
            eprintln!("csv_setCsvfield: malloc error");
            unsafe { exit(-1) };
        }
        if tmp as *mut () != 0 as *mut () {
            unsafe {
                __builtin___strncpy_chk(
                    (*p_field).data,
                    tmp as *const i8,
                    unsafe { strlen(tmp as *const i8) } + 1 as u64,
                    unsafe {
                        __builtin_object_size(
                            (*p_field).data as *const (),
                            if 2 > 1 { 1 } else { 0 },
                        )
                    },
                )
            };
            unsafe { free(tmp as *mut ()) };
        }
    }
    unsafe {
        __builtin___strncpy_chk(
            unsafe { &mut *(*p_field).data.offset(origflen as isize) },
            unsafe { &*buf.offset(offset as isize) },
            buflen as u64,
            unsafe {
                __builtin_object_size(
                    unsafe { &raw mut *(*p_field).data.offset(origflen as isize) } as *const (),
                    if 2 > 1 { 1 } else { 0 },
                )
            },
        )
    };
    unsafe { *(*p_field).data.offset((origflen + buflen) as isize) = '\u{0}' as i32 as i8 };
}

pub(crate) extern "C" fn csvfield_print_to_file(p_field_1: &Csvfield, fp: *mut FILE) -> () {
    unsafe {
        fprintf(
            fp,
            c"[%s:%d]\n".as_ptr() as *mut i8 as *const i8,
            (*p_field_1).data,
            (*p_field_1).len as i32,
        )
    };
}
