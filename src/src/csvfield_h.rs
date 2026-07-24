use super::*;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct CsvfieldN8csvfield {
    pub(crate) data: *mut i8,
    pub(crate) len: u64,
}
