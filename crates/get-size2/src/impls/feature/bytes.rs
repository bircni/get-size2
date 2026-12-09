use crate::{GetSize, GetSizeTracker};

impl GetSize for bytes::Bytes {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        // Neither the shared buffer nor its origin can be identified through the public API: two
        // views may start at the same address, and a `'static` slice looks like any other. Every
        // handle is therefore accounted for with the bytes it can reach. Spare capacity of the
        // buffer, e.g. of a `Vec` or a frozen `BytesMut` it was made from, cannot be seen.
        (self.len(), tracker)
    }
}

impl GetSize for bytes::BytesMut {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        (self.capacity(), tracker)
    }
}
