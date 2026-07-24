use super::*;
use crate::src::csvfield_h::CsvfieldN8csvfield;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Csvline {
    pub(crate) field: *mut *mut CsvfieldN8csvfield,
    pub(crate) fieldsize: u64,
    pub(crate) current_idx: u64,
    pub(crate) eol_str: *mut i8,
}
