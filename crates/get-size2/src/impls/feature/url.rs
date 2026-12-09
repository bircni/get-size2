use crate::{GetSize, GetSizeTracker};

impl GetSize for url::Url {
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        // The serialization lives in a private `String`, whose spare capacity cannot be seen.
        (self.as_str().len(), tracker)
    }
}
