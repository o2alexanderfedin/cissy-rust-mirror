use super::*;
use crate::src::range_h::RangeElement;
use crate::{
    __assert_rtn, __builtin___memset_chk, __builtin___snprintf_chk, __builtin_object_size,
    __stderrp, atoi, exit, fprintf, free, malloc, strlen,
};

pub(crate) extern "C" fn range_create() -> *mut RangeElement {
    let ptr: *mut RangeElement =
        unsafe { malloc(core::mem::size_of::<RangeElement>() as u64) } as *mut RangeElement;
    if ptr as *mut () == 0 as *mut () {
        eprintln!("rangeCreate: malloc error");
        unsafe { exit(-1) };
    }
    unsafe { (*ptr).start = -1i32 as u32 };
    unsafe { (*ptr).end = -1i32 as u32 };
    unsafe { (*ptr).next = 0 as *mut () as *mut RangeElement };
    return ptr;
}

pub(crate) extern "C" fn range_free(mut list: *mut RangeElement) -> () {
    if list as *mut () == 0 as *mut () {
        return;
    }
    let mut ptr: *mut RangeElement = list;
    while unsafe { (*ptr).next } as *mut () != 0 as *mut () {
        let ptr_next: *mut RangeElement = unsafe { (*ptr).next };
        unsafe { free(ptr as *mut ()) };
        ptr = ptr_next;
    }
    unsafe { free(ptr as *mut ()) };
    list = 0 as *mut () as *mut RangeElement;
}

pub(crate) extern "C" fn range_add_single(
    num: u32,
    mut start_of_list: *mut RangeElement,
) -> *mut RangeElement {
    if !(num > 0 as u32) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rangeAddSingle".as_ptr() as *const i8,
                c"range.c".as_ptr() as *mut i8 as *const i8,
                145,
                c"num > 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if start_of_list as *mut () == 0 as *mut () {
        start_of_list = range_create();
        unsafe { (*start_of_list).start = num };
        unsafe { (*start_of_list).rangetype = SINGLE };
        return start_of_list;
    }
    let mut ptr: *mut RangeElement = start_of_list;
    while unsafe { (*ptr).next } as *mut () != 0 as *mut () {
        ptr = unsafe { (*ptr).next };
    }
    unsafe { (*ptr).next = range_create() };
    ptr = unsafe { (*ptr).next };
    unsafe { (*ptr).start = num };
    unsafe { (*ptr).rangetype = SINGLE };
    return start_of_list;
}

pub(crate) extern "C" fn range_add_start_end(
    start: u32,
    end: u32,
    mut start_of_list: *mut RangeElement,
) -> *mut RangeElement {
    if !(start > 0 as u32) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rangeAddStartEnd".as_ptr() as *const i8,
                c"range.c".as_ptr() as *mut i8 as *const i8,
                74,
                c"start > 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if !(end >= start) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rangeAddStartEnd".as_ptr() as *const i8,
                c"range.c".as_ptr() as *mut i8 as *const i8,
                75,
                c"end >= start".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if start_of_list as *mut () == 0 as *mut () {
        start_of_list = range_create();
        unsafe { (*start_of_list).start = start };
        if start == end {
            unsafe { (*start_of_list).rangetype = SINGLE };
        } else {
            unsafe { (*start_of_list).rangetype = STARTEND };
            unsafe { (*start_of_list).end = end };
        }
        return start_of_list;
    }
    let mut ptr: *mut RangeElement = start_of_list;
    while unsafe { (*ptr).next } as *mut () != 0 as *mut () {
        ptr = unsafe { (*ptr).next };
    }
    unsafe { (*ptr).next = range_create() };
    ptr = unsafe { (*ptr).next };
    unsafe { (*ptr).start = start };
    if end == start {
        unsafe { (*ptr).rangetype = SINGLE };
    } else {
        unsafe { (*ptr).rangetype = STARTEND };
        unsafe { (*ptr).end = end };
    }
    return start_of_list;
}

pub(crate) extern "C" fn range_add_greater_equal(
    num: u32,
    mut start_of_list: *mut RangeElement,
) -> *mut RangeElement {
    if !(num >= 0 as u32) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rangeAddGreaterEqual".as_ptr() as *const i8,
                c"range.c".as_ptr() as *mut i8 as *const i8,
                116,
                c"num >= 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if start_of_list as *mut () == 0 as *mut () {
        start_of_list = range_create();
        unsafe { (*start_of_list).start = num };
        unsafe { (*start_of_list).rangetype = GREATEREQUAL };
        return start_of_list;
    }
    let mut ptr: *mut RangeElement = start_of_list;
    while unsafe { (*ptr).next } as *mut () != 0 as *mut () {
        ptr = unsafe { (*ptr).next };
    }
    unsafe { (*ptr).next = range_create() };
    ptr = unsafe { (*ptr).next };
    unsafe { (*ptr).start = num };
    unsafe { (*ptr).rangetype = GREATEREQUAL };
    return start_of_list;
}

#[allow(unused_doc_comments)]
pub(crate) extern "C" fn range_contains_num(num: u32, start_of_list: *mut RangeElement) -> bool {
    if !(start_of_list as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rangeContainsNum".as_ptr() as *const i8,
                c"range.c".as_ptr() as *mut i8 as *const i8,
                233,
                c"startOfList != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if !(num >= 0 as u32) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rangeContainsNum".as_ptr() as *const i8,
                c"range.c".as_ptr() as *mut i8 as *const i8,
                234,
                c"num >= 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    let mut ptr: *mut RangeElement = start_of_list;
    loop {
        if unsafe { (*ptr).rangetype } == SINGLE && unsafe { (*ptr).start } == num {
            /// find field
            /// return state
            return 1;
        }
        if unsafe { (*ptr).rangetype } == GREATEREQUAL && num >= unsafe { (*ptr).start } {
            return 1;
        }
        if unsafe { (*ptr).rangetype } == STARTEND
            && num >= unsafe { (*ptr).start }
            && num <= unsafe { (*ptr).end }
        {
            ///debug(50, "char(%c)(%d)(%d)(%d)\n", c, (int)c, *end, buflen);
            return 1;
        }
        ptr = unsafe { (*ptr).next };
        if ptr as *mut () == 0 as *mut () {
            return 0;
        }
    }
}

pub(crate) extern "C" fn range_element_to_string(
    buf: *mut i8,
    bufsize: u32,
    element: *mut RangeElement,
) -> *mut i8 {
    if !(bufsize >= 0 as u32) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rangeElementToString".as_ptr() as *const i8,
                c"range.c".as_ptr() as *mut i8 as *const i8,
                175,
                c"bufsize >= 0".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    if !(element as *mut () != 0 as *mut ()) as i32 as i64 != 0 {
        unsafe {
            __assert_rtn(
                c"rangeElementToString".as_ptr() as *const i8,
                c"range.c".as_ptr() as *mut i8 as *const i8,
                176,
                c"element != NULL".as_ptr() as *mut i8 as *const i8,
            )
        }
    } else {
        {
            let _ = 0;
        }
    };
    '__s16: {
        match unsafe { (*element).rangetype } {
            SINGLE => {
                unsafe {
                    __builtin___snprintf_chk(
                        buf,
                        bufsize as u64,
                        0,
                        unsafe {
                            __builtin_object_size(buf as *const (), if 2 > 1 { 1 } else { 0 })
                        },
                        c"[%d]".as_ptr() as *mut i8 as *const i8,
                        unsafe { (*element).start },
                    )
                };
                return buf;
            }
            GREATEREQUAL => {
                unsafe {
                    __builtin___snprintf_chk(
                        buf,
                        bufsize as u64,
                        0,
                        unsafe {
                            __builtin_object_size(buf as *const (), if 2 > 1 { 1 } else { 0 })
                        },
                        c"[%d-]".as_ptr() as *mut i8 as *const i8,
                        unsafe { (*element).start },
                    )
                };
                return buf;
            }
            STARTEND => {
                unsafe {
                    __builtin___snprintf_chk(
                        buf,
                        bufsize as u64,
                        0,
                        unsafe {
                            __builtin_object_size(buf as *const (), if 2 > 1 { 1 } else { 0 })
                        },
                        c"[%d-%d]".as_ptr() as *mut i8 as *const i8,
                        unsafe { (*element).start },
                        unsafe { (*element).end },
                    )
                };
                return buf;
            }
            EMPTY => {
                unsafe {
                    __builtin___snprintf_chk(
                        buf,
                        bufsize as u64,
                        0,
                        unsafe {
                            __builtin_object_size(buf as *const (), if 2 > 1 { 1 } else { 0 })
                        },
                        c"[]".as_ptr() as *mut i8 as *const i8,
                    )
                };
                return buf;
            }
            _ => {
                return buf;
            }
        }
    }
}

#[allow(unused_doc_comments)]
pub(crate) extern "C" fn parse_int_ranges(text: *const i8) -> *mut RangeElement {
    unsafe {
        let mut state: i32 = 0;
        let flag_dash: i32 = 1;
        let mut i: i32 = 0;
        let mut numbuf: [i8; 1024] = [0; 1024];
        let mut numbufi: i32 = 0;
        let mut rv: *mut RangeElement = 0 as *mut () as *mut RangeElement;
        let mut start: i32 = 0;
        let mut end: i32 = 0;
        unsafe {
            __builtin___memset_chk(
                &raw mut numbuf[0 as usize] as *mut i8 as *mut (),
                0,
                core::mem::size_of::<[i8; 1024]>() as u64,
                unsafe {
                    __builtin_object_size(&raw mut numbuf[0 as usize] as *mut i8 as *const (), 0)
                },
            )
        };
        numbufi = 0;
        {
            i = 0;
            '__b17: loop {
                if !((i as u64) < unsafe { strlen(text) }) {
                    break '__b17;
                }
                '__c17: loop {
                    if unsafe { *text.offset(i as isize) } as i32 >= '0' as i32
                        && unsafe { *text.offset(i as isize) } as i32 <= '9' as i32
                    {
                        numbuf[numbufi as usize] = unsafe { *text.offset(i as isize) } as i8;
                        {
                            let __p = &mut numbufi;
                            let __t = *__p;
                            *__p += 1;
                            __t
                        };
                    } else if unsafe { *text.offset(i as isize) } as i32 == '-' as i32 {
                        if state & flag_dash != 0 {
                            eprintln!("error: too many dashes in range");
                            unsafe { exit(-1) };
                        }
                        state |= flag_dash;
                        if numbufi == 0 {
                            eprintln!("error: range cannot start with '-'");

                            ///init
                            unsafe {
                                exit(-1)
                            };
                        }
                        start =
                            unsafe { atoi(&raw mut numbuf[0 as usize] as *mut i8 as *const i8) };
                        if start <= 0 {
                            eprintln!("error: start range <= 0");
                            unsafe { exit(-1) };
                        }
                        unsafe {
                            __builtin___memset_chk(
                                &raw mut numbuf[0 as usize] as *mut i8 as *mut (),
                                0,
                                core::mem::size_of::<[i8; 1024]>() as u64,
                                unsafe {
                                    __builtin_object_size(
                                        &raw mut numbuf[0 as usize] as *mut i8 as *const (),
                                        0,
                                    )
                                },
                            )
                        };
                        numbufi = 0;
                    } else if unsafe { *text.offset(i as isize) } as i32 == ',' as i32 {
                        if numbufi == 0 {
                            if flag_dash != 0 {
                                rv = range_add_greater_equal(start as u32, rv);
                            }
                        } else if start > 0 {
                            end = unsafe {
                                atoi(&raw mut numbuf[0 as usize] as *mut i8 as *const i8)
                            };
                            if end <= 0 || start > end {
                                eprintln!("error: illegal start/end ranges");
                                unsafe { exit(-1) };
                            }
                            rv = range_add_start_end(start as u32, end as u32, rv);
                        } else {
                            start = unsafe {
                                atoi(&raw mut numbuf[0 as usize] as *mut i8 as *const i8)
                            };
                            rv = range_add_single(start as u32, rv);
                        }
                        unsafe {
                            __builtin___memset_chk(
                                &raw mut numbuf[0 as usize] as *mut i8 as *mut (),
                                0,
                                core::mem::size_of::<[i8; 1024]>() as u64,
                                unsafe {
                                    __builtin_object_size(
                                        &raw mut numbuf[0 as usize] as *mut i8 as *const (),
                                        0,
                                    )
                                },
                            )
                        };
                        numbufi = 0;
                        start = 0;
                        end = 0;
                        state = 0;
                    }
                    break '__c17;
                }
                {
                    let __p = &mut i;
                    let __t = *__p;
                    *__p += 1;
                    __t
                };
            }
        }
        if numbufi == 0 {
            if flag_dash != 0 {
                rv = range_add_greater_equal(start as u32, rv);
            }
        } else if start > 0 {
            end = unsafe { atoi(&raw mut numbuf[0 as usize] as *mut i8 as *const i8) };
            if end <= 0 || start > end {
                unsafe {
                    fprintf(
                        __stderrp,
                        c"error: illegal start/end range %s\n".as_ptr() as *mut i8 as *const i8,
                        text,
                    )
                };
                unsafe { exit(-1) };
            }
            rv = range_add_start_end(start as u32, end as u32, rv);
        } else {
            start = unsafe { atoi(&raw mut numbuf[0 as usize] as *mut i8 as *const i8) };
            rv = range_add_single(start as u32, rv);
        }
        return rv;
    }
}
