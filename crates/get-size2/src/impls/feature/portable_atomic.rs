use crate::GetSize;

// `portable-atomic` provides atomic types beyond those of the target, including the 64-bit ones on
// 32-bit targets (e.g. ppc32) which have no `core::sync::atomic::AtomicU64`/`AtomicI64` (see issue
// #54). These impls let crates that reach for `portable_atomic` on such targets still measure size.
//
// Like their `core::sync::atomic` counterparts in `impls/core_impls/primitives.rs` (and
// `references.rs` for `AtomicPtr`), these are stack-only types, so the default `get_heap_size`
// (returning 0) is correct.
//
// A few targets cannot even load and store atomically (e.g. `armv4t` and `thumbv4t`). There
// `portable-atomic` only provides its types once it is told how to disable interrupts, so each
// impl is gated by the macro `portable-atomic` gates the type itself with.

portable_atomic::cfg_has_atomic_8! {
    impl GetSize for portable_atomic::AtomicBool {}
    impl GetSize for portable_atomic::AtomicI8 {}
    impl GetSize for portable_atomic::AtomicU8 {}
}

portable_atomic::cfg_has_atomic_16! {
    impl GetSize for portable_atomic::AtomicI16 {}
    impl GetSize for portable_atomic::AtomicU16 {}
}

portable_atomic::cfg_has_atomic_32! {
    impl GetSize for portable_atomic::AtomicI32 {}
    impl GetSize for portable_atomic::AtomicU32 {}
}

portable_atomic::cfg_has_atomic_ptr! {
    impl GetSize for portable_atomic::AtomicIsize {}
    impl GetSize for portable_atomic::AtomicUsize {}
    impl<T> GetSize for portable_atomic::AtomicPtr<T> {}
}

// The 64 and 128 bit atomics are emulated by a fallback wherever they are not native. That
// fallback needs compare-and-swap, which a few bare metal targets (like `thumbv6m`) lack. There
// the types only exist once `portable-atomic` is told how to disable interrupts: through its
// `critical-section` feature, which the `portable-atomic-critical-section` feature of this crate
// enables, or through its `portable_atomic_unsafe_assume_single_core` cfg. The macros follow
// whichever way was chosen, even when another crate enabled it.

portable_atomic::cfg_has_atomic_64! {
    impl GetSize for portable_atomic::AtomicI64 {}
    impl GetSize for portable_atomic::AtomicU64 {}
}

portable_atomic::cfg_has_atomic_128! {
    impl GetSize for portable_atomic::AtomicI128 {}
    impl GetSize for portable_atomic::AtomicU128 {}
}
