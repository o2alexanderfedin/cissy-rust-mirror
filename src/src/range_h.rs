use super::*;

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct RangeElement {
    pub(crate) start: u32,
    pub(crate) end: u32,
    pub(crate) rangetype: u32,
    pub(crate) next: *mut RangeElement,
}
