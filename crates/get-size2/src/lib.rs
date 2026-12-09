#![doc = include_str!("./lib.md")]
// `doc_cfg` enables the automatic feature badges on docs.rs, so every `std`, `alloc` and
// optional dependency gated item shows what it requires.
#![cfg_attr(docsrs, feature(doc_cfg))]
#![no_std]
// Not part of the workspace lints, since those apply to the examples as well, which would then
// have to document every item they declare.
#![warn(missing_docs)]

#[cfg(feature = "alloc")]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[cfg(feature = "derive")]
pub use get_size_derive2::*;

mod impls;
mod tracker;
pub use tracker::*;

/// Names the generated implementations rely on, whatever the scope of the deriving type holds.
///
/// Not part of the public API: the derive macro is its only user. Items are only ever added
/// within a minor version, so that the derive macros of earlier releases of the same series keep
/// working. A derive macro of the series may therefore only use the items its first release has.
#[doc(hidden)]
pub mod __private {
    pub use core::primitive::usize;
}

/// Determines how many bytes the object occupies inside the heap.
#[must_use]
pub fn heap_size<T: GetSize>(value: &T) -> usize {
    value.get_heap_size()
}

/// The tracker used by [`GetSize::get_heap_size`] and [`GetSize::get_size`].
///
/// This is [`StandardTracker`] if the `alloc` feature is active, since tracking requires an
/// allocated set of already seen addresses. Without `alloc` there is no shared ownership type
/// (`Rc`/`Arc`) to track, so [`NoTracker`] is used instead.
#[cfg(feature = "alloc")]
pub type DefaultTracker = StandardTracker;

/// The tracker used by [`GetSize::get_heap_size`] and [`GetSize::get_size`].
///
/// This is `StandardTracker` if the `alloc` feature is active, since tracking requires an
/// allocated set of already seen addresses. Without `alloc` there is no shared ownership type
/// (`Rc`/`Arc`) to track, so [`NoTracker`] is used instead. [`GetSize::get_heap_size`] creates it
/// with [`NoTracker::new(true)`](NoTracker::new), unlike `DefaultTracker::default()`, which
/// answers `false`.
#[cfg(not(feature = "alloc"))]
pub type DefaultTracker = NoTracker;

/// Creates a fresh [`DefaultTracker`].
///
/// An implementation detail of [`GetSize::get_heap_size`], and of the implementations generated
/// by earlier versions of the derive macro. Create the tracker you need directly instead.
#[cfg(feature = "alloc")]
#[doc(hidden)]
#[must_use]
pub const fn default_tracker() -> DefaultTracker {
    StandardTracker::new()
}

/// Creates a fresh [`DefaultTracker`].
///
/// An implementation detail of [`GetSize::get_heap_size`], and of the implementations generated
/// by earlier versions of the derive macro. Create the tracker you need directly instead.
#[cfg(not(feature = "alloc"))]
#[doc(hidden)]
#[must_use]
pub const fn default_tracker() -> DefaultTracker {
    NoTracker::new(true)
}

/// Determine the size in bytes an object occupies inside RAM.
pub trait GetSize: Sized {
    /// Determines how many bytes this object occupies inside the stack.
    ///
    /// The default implementation uses [`size_of`] and should work for almost all types. An
    /// override has to return the same value: some collections compute the layout of their
    /// allocation from the element type itself, others multiply this value with their capacity.
    #[must_use]
    fn get_stack_size() -> usize {
        size_of::<Self>()
    }

    /// Determines how many bytes this object occupies inside the heap.
    ///
    /// The default implementation simply delegates to [`get_heap_size_with_tracker`](Self::get_heap_size_with_tracker)
    /// with a fresh [`DefaultTracker`], so an allocation which is shared through several `Rc` or
    /// `Arc` handles inside this object is only accounted for once. Pass
    /// [`NoTracker::new(true)`](NoTracker::new) to
    /// [`get_heap_size_with_tracker`](Self::get_heap_size_with_tracker) to count every handle,
    /// but not for a value which may hold a reference cycle, which it would never finish
    /// measuring.
    ///
    /// This method is not meant to be implemented directly, and only exists for convenience.
    #[must_use]
    fn get_heap_size(&self) -> usize {
        let tracker = default_tracker();
        Self::get_heap_size_with_tracker(self, tracker).0
    }

    /// Determines how many bytes this object occupies inside the heap while using a `tracker`.
    ///
    /// The default implementation returns 0, assuming the object is fully allocated on the stack.
    /// It must be adjusted as appropriate for objects which hold data inside the heap.
    fn get_heap_size_with_tracker<T: GetSizeTracker>(&self, tracker: T) -> (usize, T) {
        (0, tracker)
    }

    /// Determines the total size of the object.
    ///
    /// The default implementation simply adds up the results of [`get_stack_size`](Self::get_stack_size)
    /// and [`get_heap_size`](Self::get_heap_size) and is not meant to be changed.
    #[must_use]
    fn get_size(&self) -> usize {
        Self::get_stack_size() + GetSize::get_heap_size(self)
    }

    /// Determines the total size of the object while using a `tracker`.
    ///
    /// The default implementation simply adds up the results of [`get_stack_size`](Self::get_stack_size)
    /// and [`get_heap_size_with_tracker`](Self::get_heap_size_with_tracker) and is not meant to
    /// be changed.
    fn get_size_with_tracker<T: GetSizeTracker>(&self, tracker: T) -> (usize, T) {
        let stack_size = Self::get_stack_size();
        let (heap_size, tracker) = Self::get_heap_size_with_tracker(self, tracker);
        (stack_size + heap_size, tracker)
    }
}
