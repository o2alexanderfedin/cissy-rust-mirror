use super::*;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Csvline {
    pub(crate) field: *mut *mut Csvfield,
    pub(crate) fieldsize: u64,
    pub(crate) current_idx: u64,
    pub(crate) eol_str: *mut i8,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Csvfield {
    pub(crate) data: *mut i8,
    pub(crate) len: u64,
}
