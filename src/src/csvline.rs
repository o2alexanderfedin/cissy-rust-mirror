use super::*;
use crate::src::csvfield::{csvfield_append, csvfield_create, csvfield_reset, csvfield_set};
use crate::src::csvline_h::{Csvfield, Csvline};
use crate::{
    __builtin___memcpy_chk, __builtin_object_size, __stderrp, exit, fprintf, free, malloc, FILE,
};

pub(crate) extern "C" fn csvline_print_to_file(cline: &Csvline, fp: *mut FILE) -> () {
    unsafe {
        unsafe { fprintf(fp, c"[[".as_ptr() as *mut i8 as *const i8) };
        let mut i: i32 = 0;
        {
            i = 0;
            '__b0: loop {
                if !((i as u64) < (*cline).fieldsize) {
                    break '__b0;
                }
                '__c0: loop {
                    unsafe {
                        fprintf(
                            __stderrp,
                            c"[%s:%d]".as_ptr() as *mut i8 as *const i8,
                            unsafe { (*unsafe { *(*cline).field.offset(i as isize) }).data },
                            unsafe { (*unsafe { *(*cline).field.offset(i as isize) }).len } as i32,
                        )
                    };
                    break '__c0;
                }
                {
                    let __p = &mut i;
                    let __t = *__p;
                    *__p += 1;
                    __t
                };
            }
        }
        unsafe { fprintf(fp, c"]".as_ptr() as *mut i8 as *const i8) };
        unsafe {
            fprintf(
                fp,
                c"fs(%d):".as_ptr() as *mut i8 as *const i8,
                (*cline).fieldsize as i32,
            )
        };
        unsafe {
            fprintf(
                fp,
                c"i(%d)".as_ptr() as *mut i8 as *const i8,
                (*cline).current_idx as i32,
            )
        };
        unsafe { fprintf(fp, c"]\n".as_ptr() as *mut i8 as *const i8) };
    }
}

pub(crate) extern "C" fn csvline_get_field_cnt(cline: &Csvline) -> u64 {
    return (*cline).current_idx;
}

pub(crate) extern "C" fn csvline_get_field(cline: &Csvline, idx: u64) -> *mut i8 {
    if idx >= (*cline).current_idx {
        return c"".as_ptr() as *mut i8;
    }
    return unsafe { (*unsafe { *(*cline).field.add(idx as usize) }).data };
}

pub(crate) extern "C" fn csvline_reset(ptr: &mut Csvline) -> () {
    let mut i: i32 = 0;
    {
        i = 0;
        '__b9: loop {
            if !((i as u64) < (*ptr).fieldsize) {
                break '__b9;
            }
            '__c9: loop {
                if unsafe { *(*ptr).field.offset(i as isize) } as *mut () != 0 as *mut () {
                    csvfield_reset(unsafe { &mut *unsafe { *(*ptr).field.offset(i as isize) } });
                }
                break '__c9;
            }
            {
                let __p = &mut i;
                let __t = *__p;
                *__p += 1;
                __t
            };
        }
    }
    (*ptr).current_idx = 0 as u64;
    (*ptr).eol_str = c"\n".as_ptr() as *mut i8;
}

pub(crate) extern "C" fn csvline_create() -> *mut Csvline {
    let ptr: *mut Csvline =
        unsafe { malloc(core::mem::size_of::<Csvline>() as u64) } as *mut Csvline;
    if ptr as *mut () == 0 as *mut () {
        eprintln!("error: malloc");
        unsafe { exit(-1) };
    }
    unsafe { (*ptr).field = 0 as *mut () as *mut *mut Csvfield };
    unsafe { (*ptr).fieldsize = 0 as u64 };
    unsafe { (*ptr).current_idx = 0 as u64 };
    unsafe { (*ptr).eol_str = c"\n".as_ptr() as *mut i8 };
    return ptr;
}

pub(crate) extern "C" fn csvline_add_field(
    cline: &mut Csvline,
    txtfield: *const i8,
    fieldstartidx: i32,
    fieldlen: i32,
) -> () {
    if (*cline).fieldsize <= (*cline).current_idx {
        let tmp: *mut *mut Csvfield = (*cline).field;
        (*cline).field = unsafe {
            malloc(
                (*cline)
                    .fieldsize
                    .wrapping_add(10 as u64)
                    .wrapping_mul(core::mem::size_of::<*mut Csvfield>() as u64),
            )
        } as *mut *mut Csvfield;
        if (*cline).field as *mut () == 0 as *mut () {
            eprintln!("error: malloc");
            unsafe { exit(-1) };
        }
        if tmp as *mut () != 0 as *mut () {
            unsafe {
                __builtin___memcpy_chk(
                    (*cline).field as *mut (),
                    tmp as *const (),
                    (*cline).fieldsize * core::mem::size_of::<*mut Csvfield>() as u64,
                    unsafe { __builtin_object_size((*cline).field as *const (), 0) },
                )
            };
            unsafe { free(tmp as *mut ()) };
        }
        (*cline).fieldsize = (*cline).fieldsize.wrapping_add(10 as u64);
        let mut i: i32 = 0;
        {
            i = (*cline).fieldsize.wrapping_sub(10 as u64) as i32;
            '__b10: loop {
                if !((i as u64) < (*cline).fieldsize) {
                    break '__b10;
                }
                '__c10: loop {
                    unsafe { *(*cline).field.offset(i as isize) = csvfield_create() };
                    break '__c10;
                }
                {
                    let __p = &mut i;
                    let __t = *__p;
                    *__p += 1;
                    __t
                };
            }
        }
    }
    csvfield_set(
        unsafe { &mut *unsafe { *(*cline).field.add((*cline).current_idx as usize) } },
        txtfield,
        fieldstartidx,
        fieldlen,
    );
    {
        let __p = &mut (*cline).current_idx;
        let __t = *__p;
        *__p = (*__p).wrapping_add(1);
        __t
    };
}

pub(crate) extern "C" fn csvline_append_field(
    cline: &Csvline,
    txtfield: *const i8,
    fieldstartidx: i32,
    fieldlen: i32,
) -> () {
    csvfield_append(
        unsafe {
            &mut *unsafe {
                *(*cline)
                    .field
                    .add((*cline).current_idx.wrapping_sub(1 as u64) as usize)
            }
        },
        txtfield,
        fieldstartidx,
        fieldlen,
    );
}
