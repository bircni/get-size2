use std::boxed::Box;
use std::ffi::{OsStr, OsString};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc;
use std::time::{Instant, SystemTime};

#[cfg(target_has_atomic = "ptr")]
use crate::impls::layout::ArcCounters;
use crate::impls::layout::{RcCounters, impl_size_shared_unsized};
use crate::{GetSize, GetSizeTracker};

impl GetSize for OsString {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.capacity(), tracker)
    }
}

impl GetSize for PathBuf {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.capacity(), tracker)
    }
}

impl GetSize for Box<OsStr> {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.len(), tracker)
    }
}

impl GetSize for Box<Path> {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.as_os_str().len(), tracker)
    }
}

impl_size_shared_unsized!(Rc<OsStr>, RcCounters);
impl_size_shared_unsized!(Rc<Path>, RcCounters);
#[cfg(target_has_atomic = "ptr")]
impl_size_shared_unsized!(Arc<OsStr>, ArcCounters);
#[cfg(target_has_atomic = "ptr")]
impl_size_shared_unsized!(Arc<Path>, ArcCounters);

impl GetSize for std::fs::DirBuilder {}
impl GetSize for std::fs::File {}
impl GetSize for std::fs::FileType {}
impl GetSize for std::fs::Metadata {}
impl GetSize for std::fs::OpenOptions {}
impl GetSize for std::fs::Permissions {}

// Unlike the types above, these two privately hold heap memory: a handle to the directory with
// its root path, shared by a `ReadDir` and its entries, and on Unix the entry's own copy of its
// file name. Their public API offers no way to reach it without allocating, so it is knowingly
// reported as `0`, as listed in the Accuracy section of the crate documentation.
impl GetSize for std::fs::DirEntry {}
impl GetSize for std::fs::ReadDir {}

impl GetSize for Instant {}
impl GetSize for SystemTime {}

impl<T> GetSize for BufReader<T>
where
    T: GetSize,
{
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        let (total, tracker) = T::get_heap_size_with_tracker(self.get_ref(), tracker);
        (total + self.capacity(), tracker)
    }
}

impl<T> GetSize for BufWriter<T>
where
    T: GetSize + Write,
{
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        let (total, tracker) = T::get_heap_size_with_tracker(self.get_ref(), tracker);
        (total + self.capacity(), tracker)
    }
}
