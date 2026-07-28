use super::*;
use crate::src::csvline::{
    csvline_add_field, csvline_create, csvline_get_field, csvline_get_field_cnt,
    csvline_print_to_file, csvline_reset,
};
use crate::src::csvline_h::Csvline;
use crate::src::range_h::RangeElement;
use crate::{__stderrp, __stdoutp, exit, fprintf, printf, strlen, vfprintf, FILE};

pub const MAXCOL: i32 = 1024;

/// Globals
pub(crate) static mut g_line_cnt: i32 = unsafe { core::mem::zeroed() };

///Global parameters
pub(crate) static mut gp_input: *mut FILE = unsafe { core::mem::zeroed() };

pub(crate) static mut gp_output: *mut FILE = unsafe { core::mem::zeroed() };

pub(crate) static mut gp_delim_in: i8 = unsafe { core::mem::zeroed() };

pub(crate) static mut gp_delim_out: i8 = unsafe { core::mem::zeroed() };

pub(crate) static mut gp_quote_in: i8 = unsafe { core::mem::zeroed() };

pub(crate) static mut gp_quote_out: i8 = unsafe { core::mem::zeroed() };

pub(crate) static mut gp_end_line: *mut i8 = unsafe { core::mem::zeroed() };

pub(crate) static mut gp_allow_binary_flag: bool = 0;

pub(crate) static mut gp_verbose: i32 = unsafe { core::mem::zeroed() };

pub(crate) static mut gp_out_columns: *mut RangeElement = 0 as *mut () as *mut RangeElement;

pub(crate) static mut rv_state_normal: i32 = 0;

pub(crate) static mut rv_state_multiline: i32 = 1;

pub(crate) static mut rv_state_eol: i32 = 2;

pub(crate) static mut rv_delim: i32 = 4;

pub(crate) unsafe extern "C" fn debug(level: i32, fmt: *mut i8, mut __va0: ...) -> () {
    unsafe {
        if level <= gp_verbose {
            let mut args: *mut i8 = core::ptr::null_mut();
            unsafe { args = core::mem::transmute_copy(&__va0) };
            unsafe { vfprintf(__stderrp, fmt as *const i8, args) };
            ();
        }
    }
}

///
/// Change quote char if needed.
#[allow(unused_doc_comments)]
pub(crate) extern "C" fn format_output(str: &*mut i8) -> () {
    unsafe {
        unsafe { debug(100, c"formatOutput:start\n".as_ptr() as *mut i8) };
        if gp_quote_in as i32 == gp_quote_out as i32 {
            return;
        }
        let slen: i32 = unsafe { strlen(*str as *const i8) } as i32;
        if slen < 2 {
            return;
        }
        unsafe { debug(100, c"formatOutput:slen(%d)\n".as_ptr() as *mut i8, slen) };
        unsafe {
            debug(
                100,
                c"formatOutput:str[%d](%c) str[%d](%c)\n".as_ptr() as *mut i8,
                0,
                unsafe { *(*str).offset(0 as isize) } as i32,
                slen - 1,
                unsafe { *(*str).offset(2 as isize) } as i32,
            )
        };
        if unsafe { *(*str).offset(0 as isize) } as i32 == gp_quote_in as i32
            && unsafe { *(*str).offset((slen - 1) as isize) } as i32 == gp_quote_in as i32
        {
            /// modify in place for efficiency
            unsafe {
                debug(100, c"formatOutput:quoted\n".as_ptr() as *mut i8)
            };
            unsafe { *(*str).offset(0 as isize) = gp_quote_out };
            unsafe { *(*str).offset((slen - 1) as isize) = gp_quote_out };
        }
        return;
    }
}

#[allow(unused_doc_comments)]
pub(crate) extern "C" fn output_line(cline: *mut Csvline) -> () {
    unsafe {
        unsafe { debug(50, c"outputLine:start\n".as_ptr() as *mut i8) };
        if cline as *mut () == 0 as *mut () {
            return;
        }
        if gp_out_columns as *mut () == 0 as *mut () {
            /// print all
            unsafe {
                debug(50, c"outputLine:printall\n".as_ptr() as *mut i8)
            };
            let fieldcnt: i32 = csvline_get_field_cnt(unsafe { &*cline }) as i32;
            let mut i: i32 = 0;
            {
                i = 0;
                '__b1: loop {
                    if !(i < fieldcnt) {
                        break '__b1;
                    }
                    '__c1: loop {
                        let mut str: *mut i8 = csvline_get_field(unsafe { &*cline }, i as u64);
                        format_output(&str);
                        unsafe { fprintf(gp_output, c"%s".as_ptr() as *mut i8 as *const i8, str) };
                        if i + 1 != fieldcnt {
                            unsafe {
                                fprintf(
                                    gp_output,
                                    c"%c".as_ptr() as *mut i8 as *const i8,
                                    gp_delim_out as i32,
                                )
                            };
                        }
                        break '__c1;
                    }
                    {
                        let __p = &mut i;
                        let __t = *__p;
                        *__p += 1;
                        __t
                    };
                }
            }
        } else {
            unsafe { debug(50, c"outputLine:printranges\n".as_ptr() as *mut i8) };
            let mut list: *mut RangeElement = gp_out_columns;
            let col_cnt: i32 = csvline_get_field_cnt(unsafe { &*cline }) as i32;
            '__b2: loop {
                '__c2: loop {
                    '__s3: {
                        match unsafe { (*list).rangetype } {
                            EMPTY => {}
                            SINGLE => {
                                unsafe {
                                    debug(
                                        50,
                                        c"outputLine:single(%d)\n".as_ptr() as *mut i8,
                                        unsafe { (*list).start },
                                    )
                                };
                                let mut str: *mut i8 =
                                    csvline_get_field(unsafe { &*cline }, unsafe {
                                        (*list).start.wrapping_sub(1 as u32)
                                    }
                                        as u64);
                                format_output(&str);
                                if unsafe { strlen(str as *const i8) } == 0 as u64 {
                                } else {
                                    unsafe {
                                        fprintf(
                                            gp_output,
                                            c"%s".as_ptr() as *mut i8 as *const i8,
                                            str,
                                        )
                                    };
                                }
                                if unsafe { (*list).next } as *mut () != 0 as *mut () {
                                    unsafe {
                                        fprintf(
                                            gp_output,
                                            c"%c".as_ptr() as *mut i8 as *const i8,
                                            gp_delim_out as i32,
                                        )
                                    };
                                }
                            }
                            STARTEND => {
                                unsafe {
                                    debug(
                                        50,
                                        c"outputLine:startend (%d - %d)\n".as_ptr() as *mut i8,
                                        unsafe { (*list).start },
                                        unsafe { (*list).end },
                                    )
                                };
                                {
                                    let mut i: i32 = 0;
                                    let mut str: *mut i8 = 0 as *mut () as *mut i8;
                                    {
                                        i = unsafe { (*list).start.wrapping_sub(1 as u32) } as i32;
                                        '__b4: loop {
                                            if !(((i + 1) as u32) < unsafe { (*list).end }) {
                                                break '__b4;
                                            }
                                            '__c4: loop {
                                                str =
                                                    csvline_get_field(unsafe { &*cline }, i as u64);
                                                format_output(&str);
                                                if unsafe { strlen(str as *const i8) } == 0 as u64 {
                                                    unsafe {
                                                        fprintf(
                                                            gp_output,
                                                            c"%c".as_ptr() as *mut i8 as *const i8,
                                                            gp_delim_out as i32,
                                                        )
                                                    };
                                                } else {
                                                    unsafe {
                                                        fprintf(
                                                            gp_output,
                                                            c"%s%c".as_ptr() as *mut i8
                                                                as *const i8,
                                                            str,
                                                            gp_delim_out as i32,
                                                        )
                                                    };
                                                }
                                                break '__c4;
                                            }
                                            {
                                                let __p = &mut i;
                                                let __t = *__p;
                                                *__p += 1;
                                                __t
                                            };
                                        }
                                    }
                                    let last: i32 =
                                        unsafe { (*list).end.wrapping_sub(1 as u32) } as i32;
                                    if last >= col_cnt {
                                        break '__s3;
                                    }
                                    str = csvline_get_field(unsafe { &*cline }, last as u64);
                                    format_output(&str);
                                    if unsafe { strlen(str as *const i8) } == 0 as u64 {
                                    } else {
                                        unsafe {
                                            fprintf(
                                                gp_output,
                                                c"%s".as_ptr() as *mut i8 as *const i8,
                                                str,
                                            )
                                        };
                                    }
                                }
                                if unsafe { (*list).next } as *mut () != 0 as *mut () {
                                    unsafe {
                                        fprintf(
                                            gp_output,
                                            c"%c".as_ptr() as *mut i8 as *const i8,
                                            gp_delim_out as i32,
                                        )
                                    };
                                }
                            }
                            GREATEREQUAL => {
                                unsafe {
                                    debug(50, c"outputLine:greaterequal\n".as_ptr() as *mut i8)
                                };
                                {
                                    let mut i: i32 = 0;
                                    let mut str: *mut i8 = c"".as_ptr() as *mut i8;
                                    {
                                        i = unsafe { (*list).start.wrapping_sub(1 as u32) } as i32;
                                        '__b5: loop {
                                            if !(i + 1 < col_cnt) {
                                                break '__b5;
                                            }
                                            '__c5: loop {
                                                str =
                                                    csvline_get_field(unsafe { &*cline }, i as u64);
                                                format_output(&str);
                                                if unsafe { strlen(str as *const i8) } == 0 as u64 {
                                                } else {
                                                    unsafe {
                                                        fprintf(
                                                            gp_output,
                                                            c"%s%c".as_ptr() as *mut i8
                                                                as *const i8,
                                                            str,
                                                            gp_delim_out as i32,
                                                        )
                                                    };
                                                }
                                                break '__c5;
                                            }
                                            {
                                                let __p = &mut i;
                                                let __t = *__p;
                                                *__p += 1;
                                                __t
                                            };
                                        }
                                    }
                                    let last: i32 = col_cnt - 1;
                                    str = csvline_get_field(unsafe { &*cline }, last as u64);
                                    format_output(&str);
                                    if unsafe { strlen(str as *const i8) } == 0 as u64 {
                                    } else {
                                        unsafe {
                                            fprintf(
                                                gp_output,
                                                c"%s".as_ptr() as *mut i8 as *const i8,
                                                str,
                                            )
                                        };
                                    }
                                }
                                if unsafe { (*list).next } as *mut () != 0 as *mut () {
                                    unsafe {
                                        fprintf(
                                            gp_output,
                                            c"%c".as_ptr() as *mut i8 as *const i8,
                                            gp_delim_out as i32,
                                        )
                                    };
                                }
                            }
                            _ => {
                                unsafe {
                                    debug(50, c"outputLine:default (error)\n".as_ptr() as *mut i8)
                                };
                            }
                        }
                    }
                    list = unsafe { (*list).next };
                    break '__c2;
                }
                if !(list as *mut () != 0 as *mut ()) {
                    break '__b2;
                }
            }
        }
        unsafe {
            fprintf(
                gp_output,
                c"%s".as_ptr() as *mut i8 as *const i8,
                if gp_end_line as *mut () == 0 as *mut () {
                    unsafe { (*cline).eol_str }
                } else {
                    gp_end_line
                },
            )
        };
        unsafe { debug(50, c"outputLine:end\n".as_ptr() as *mut i8) };
        return;
    }
}

pub(crate) extern "C" fn usage(fp: *mut FILE) -> () {
    let help: *const i8 =
        c"cissy [options]\n\t-i <inputfile>\t\t (defaults to stdin)\n\t-o <outputfile>\t\t (defaults to stdout)\n\n\t-c <columns>\t\t specify columns to output eg. [2][5-8][12-]\n\t-d <delimiter>\t\t set the input and output delimiter\n\t\t\t\t defaults to \',\'\n\t-di <input delimiter>\t set the input delimiter\n\t-do <output delimiter>\t set the output delimiter\n\n\t-q <quote character>\t defaults to \"\n\t-qi <quote input character>\n\t-qo <quote output character>\n\n\t-ed \t\t\t dos end of line \\r\\n\n\t-eu \t\t\t unix end of line \\n\n\t-em \t\t\t mac end of line \\r\n\n\t-b \t\t\t allow binary data\n\t-v \t\t\t send processing info to stderr\n\t-h \t\t\t help\n".as_ptr()
                as *mut i8 as *const i8;
    unsafe { fprintf(fp, help as *const i8, 0 as *mut ()) };
}

pub(crate) extern "C" fn is_bin_char(c: i8) -> bool {
    '__s6: {
        match c {
            1 => {
                return 1;
            }
            11 => {
                return 1;
            }
            12 => {
                return 1;
            }
            14 => {
                return 1;
            }
            28 => {
                return 1;
            }
            127 => {
                return 1;
            }
            _ => {}
        }
    }
    return 0;
}

/// find field
/// return state
pub(crate) extern "C" fn get_field(buf: &[i8], end: &mut i32, in_quoted_1: &mut bool) -> i32 {
    unsafe {
        let bquoted: bool = *in_quoted_1;
        {
            *end = 0;
            '__b7: loop {
                if !(*end < buf.len() as i32) {
                    break '__b7;
                }
                '__c7: loop {
                    let c: i8 = buf[*end as usize];
                    if !gp_allow_binary_flag as i32 != 0 && is_bin_char(c) {
                        unsafe {
                            fprintf(__stderrp,
                                c"error: line(%d): binary character (%d) found.  Use flag to ignore/pass\n".as_ptr()
                                        as *mut i8 as *const i8, g_line_cnt, c as i32)
                        };
                        unsafe { exit(-1) };
                    }
                    if *in_quoted_1 {
                        if c as i32 == gp_quote_in as i32 {
                            *in_quoted_1 = 0;
                        }
                    } else {
                        if c as i32 == gp_quote_in as i32 {
                            *in_quoted_1 = 1;
                        }
                        if c as i32 == gp_delim_in as i32 {
                            return rv_delim;
                        }
                        if c as i32 == '\r' as i32 {
                            return rv_state_eol;
                        }
                        if c as i32 == '\n' as i32 {
                            return rv_state_eol;
                        }
                        if c as i32 == '\u{0}' as i32 && *end == buf.len() as i32 - 1 {
                            return rv_state_eol;
                        }
                    }
                    break '__c7;
                }
                *end += 1;
            }
        }
        return rv_state_eol;
    }
}

pub(crate) extern "C" fn __main_inner(argc: i32, argv: *const *mut i8) -> Result<(), i32> {
    unsafe {
        let mut txt: [i8; 6] = [
            104 as i8, 101 as i8, 108 as i8, 108 as i8, 111 as i8, 0 as i8,
        ];
        let cline: *mut Csvline = csvline_create();
        let mut i: i32 = 0;
        {
            i = 0;
            '__b8: loop {
                if !(i < 25) {
                    break '__b8;
                }
                '__c8: loop {
                    csvline_add_field(
                        unsafe { &mut *cline },
                        &raw mut txt[0 as usize] as *mut i8 as *const i8,
                        0,
                        unsafe { strlen(&raw mut txt[0 as usize] as *mut i8 as *const i8) } as i32,
                    );
                    csvline_print_to_file(unsafe { &*cline }, __stdoutp);
                    break '__c8;
                }
                {
                    let __p = &mut i;
                    let __t = *__p;
                    *__p += 1;
                    __t
                };
            }
        }
        unsafe {
            printf(
                c"Count = %d\n".as_ptr() as *mut i8 as *const i8,
                csvline_get_field_cnt(unsafe { &*cline }) as i32,
            )
        };
        unsafe {
            printf(
                c"1st = %s\n".as_ptr() as *mut i8 as *const i8,
                csvline_get_field(unsafe { &*cline }, 0 as u64),
            )
        };
        csvline_reset(unsafe { &mut *cline });
        csvline_print_to_file(unsafe { &*cline }, __stdoutp);
        if !(cline).is_null() {}
        return Ok(());
    }
}
