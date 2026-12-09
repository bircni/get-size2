use alloc::boxed::Box;
use alloc::ffi::CString;
use alloc::rc::Rc;
use alloc::string::String;
use core::ffi::CStr;
// `Arc` is only provided by `alloc` on targets with pointer sized atomics.
#[cfg(target_has_atomic = "ptr")]
use alloc::sync::Arc;

#[cfg(target_has_atomic = "ptr")]
use crate::impls::layout::ArcCounters;
use crate::impls::layout::{RcCounters, impl_size_shared_unsized};
use crate::{GetSize, GetSizeTracker};

impl GetSize for String {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.capacity(), tracker)
    }
}

impl GetSize for CString {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.as_bytes_with_nul().len(), tracker)
    }
}

impl GetSize for Box<CStr> {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.to_bytes_with_nul().len(), tracker)
    }
}

impl GetSize for Box<str> {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.len(), tracker)
    }
}

impl_size_shared_unsized!(Rc<str>, RcCounters);
impl_size_shared_unsized!(Rc<CStr>, RcCounters);
#[cfg(target_has_atomic = "ptr")]
impl_size_shared_unsized!(Arc<str>, ArcCounters);
#[cfg(target_has_atomic = "ptr")]
impl_size_shared_unsized!(Arc<CStr>, ArcCounters);
