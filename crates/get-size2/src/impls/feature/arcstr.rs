use crate::{GetSize, GetSizeTracker};

impl GetSize for arcstr::ArcStr {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, mut tracker: Tr) -> (usize, Tr) {
        // Non-static strings are never empty, so the data pointer uniquely identifies the allocation.
        if Self::is_static(self) || !tracker.track(self.as_ptr()) {
            return (0, tracker);
        }

        // The allocation holds a length/flags word and a strong count in front of the bytes.
        (2 * size_of::<usize>() + self.len(), tracker)
    }
}

impl GetSize for arcstr::Substr {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        // A substring shares ownership of the entire parent allocation.
        arcstr::ArcStr::get_heap_size_with_tracker(self.parent(), tracker)
    }
}
