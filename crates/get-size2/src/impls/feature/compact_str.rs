use crate::{GetSize, GetSizeTracker};

/// The largest capacity a `CompactString` stores next to its pointer, in all but one byte of a
/// `usize`. A larger one, only possible on targets narrower than 64 bits, is stored in a `usize`
/// in front of the string data instead.
const MAX_INLINE_CAPACITY: usize = (usize::MAX >> 8) - 1;

impl GetSize for compact_str::CompactString {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        if !self.is_heap_allocated() {
            return (0, tracker);
        }

        let capacity = self.capacity();
        let size = if capacity > MAX_INLINE_CAPACITY {
            // The allocation is padded to the alignment of the stored capacity.
            capacity
                .saturating_add(size_of::<usize>())
                .next_multiple_of(align_of::<usize>())
        } else {
            capacity
        };

        (size, tracker)
    }
}
