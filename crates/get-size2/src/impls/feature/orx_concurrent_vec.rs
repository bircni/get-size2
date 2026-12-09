use orx_concurrent_vec::{ConcurrentElement, ConcurrentVec, IntoConcurrentPinnedVec};

use crate::{GetSize, GetSizeTracker};

// `ConcurrentVec::new()` eagerly allocates an initial fragment, so `capacity()` is nonzero even
// for an empty vector. The list of `SplitVec` fragments backing it is not counted, which is bounded
// by a small constant for the default `Doubling` growth strategy.

impl<T, P> GetSize for ConcurrentVec<T, P>
where
    T: GetSize,
    P: IntoConcurrentPinnedVec<ConcurrentElement<T>>,
{
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        let (size, tracker) = self.iter().fold((0, tracker), |(size, tracker), element| {
            let (elem_size, tracker) =
                element.map(|value: &T| T::get_heap_size_with_tracker(value, tracker));
            (size + elem_size, tracker)
        });

        let allocation_size = self.capacity() * size_of::<ConcurrentElement<T>>();
        (size + allocation_size, tracker)
    }
}
