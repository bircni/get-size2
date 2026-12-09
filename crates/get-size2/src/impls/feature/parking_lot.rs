use crate::{GetSize, GetSizeTracker};

// The locks of `parking_lot` cannot be poisoned, so unlike the `std::sync` variants in
// `impls/std_impls/sync.rs` they need no `unwrap_or_else(PoisonError::into_inner)` recovery.

impl<T> GetSize for parking_lot::Mutex<T>
where
    T: GetSize,
{
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        let guard = self.lock();
        T::get_heap_size_with_tracker(&*guard, tracker)
    }
}

impl<T> GetSize for parking_lot::FairMutex<T>
where
    T: GetSize,
{
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        let guard = self.lock();
        T::get_heap_size_with_tracker(&*guard, tracker)
    }
}

impl<T> GetSize for parking_lot::ReentrantMutex<T>
where
    T: GetSize,
{
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        // The thread already holding the lock may acquire it again.
        let guard = self.lock();
        T::get_heap_size_with_tracker(&*guard, tracker)
    }
}

impl<T> GetSize for parking_lot::RwLock<T>
where
    T: GetSize,
{
    fn get_heap_size_with_tracker<Tr: GetSizeTracker>(&self, tracker: Tr) -> (usize, Tr) {
        let guard = self.read();
        T::get_heap_size_with_tracker(&*guard, tracker)
    }
}

// Mirrors the tracker impls for the `std::sync` locks in `crate::tracker`, so a tracker can be
// shared through a `parking_lot` lock just the same.

impl<T: GetSizeTracker> GetSizeTracker for parking_lot::Mutex<T> {
    fn track<A: ?Sized>(&mut self, addr: *const A) -> bool {
        GetSizeTracker::track(self.get_mut(), addr)
    }
}

impl<T: GetSizeTracker> GetSizeTracker for parking_lot::RwLock<T> {
    fn track<A: ?Sized>(&mut self, addr: *const A) -> bool {
        GetSizeTracker::track(self.get_mut(), addr)
    }
}

impl<T: GetSizeTracker> GetSizeTracker for std::sync::Arc<parking_lot::Mutex<T>> {
    fn track<A: ?Sized>(&mut self, addr: *const A) -> bool {
        let mut guard = self.lock();
        GetSizeTracker::track(&mut *guard, addr)
    }
}

impl<T: GetSizeTracker> GetSizeTracker for std::sync::Arc<parking_lot::RwLock<T>> {
    fn track<A: ?Sized>(&mut self, addr: *const A) -> bool {
        let mut guard = self.write();
        GetSizeTracker::track(&mut *guard, addr)
    }
}
