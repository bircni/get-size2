use core::convert::Infallible;
use core::marker::{PhantomData, PhantomPinned};
use core::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};
use core::num::{
    NonZeroI8, NonZeroI16, NonZeroI32, NonZeroI64, NonZeroI128, NonZeroIsize, NonZeroU8,
    NonZeroU16, NonZeroU32, NonZeroU64, NonZeroU128, NonZeroUsize,
};
use core::sync::atomic::Ordering;
// `core` provides an atomic type wherever the target can load and store it atomically. The
// build script enables `get_size2_atomic_<width>` for those widths, since the stable
// `target_has_atomic` cfg additionally requires compare-and-swap, which e.g. `thumbv6m` lacks.
// 32-bit targets like ppc32 have no 64-bit atomics at all. See issue #54.
#[cfg(get_size2_atomic_8)]
use core::sync::atomic::{AtomicBool, AtomicI8, AtomicU8};
#[cfg(get_size2_atomic_16)]
use core::sync::atomic::{AtomicI16, AtomicU16};
#[cfg(get_size2_atomic_32)]
use core::sync::atomic::{AtomicI32, AtomicU32};
#[cfg(get_size2_atomic_64)]
use core::sync::atomic::{AtomicI64, AtomicU64};
#[cfg(get_size2_atomic_ptr)]
use core::sync::atomic::{AtomicIsize, AtomicUsize};
use core::time::Duration;

use crate::GetSize;

impl GetSize for () {}
impl GetSize for bool {}
impl GetSize for u8 {}
impl GetSize for u16 {}
impl GetSize for u32 {}
impl GetSize for u64 {}
impl GetSize for u128 {}
impl GetSize for usize {}
impl GetSize for NonZeroU8 {}
impl GetSize for NonZeroU16 {}
impl GetSize for NonZeroU32 {}
impl GetSize for NonZeroU64 {}
impl GetSize for NonZeroU128 {}
impl GetSize for NonZeroUsize {}
impl GetSize for i8 {}
impl GetSize for i16 {}
impl GetSize for i32 {}
impl GetSize for i64 {}
impl GetSize for i128 {}
impl GetSize for isize {}
impl GetSize for NonZeroI8 {}
impl GetSize for NonZeroI16 {}
impl GetSize for NonZeroI32 {}
impl GetSize for NonZeroI64 {}
impl GetSize for NonZeroI128 {}
impl GetSize for NonZeroIsize {}
impl GetSize for f32 {}
impl GetSize for f64 {}
impl GetSize for char {}

#[cfg(get_size2_atomic_8)]
impl GetSize for AtomicBool {}
#[cfg(get_size2_atomic_8)]
impl GetSize for AtomicI8 {}
#[cfg(get_size2_atomic_16)]
impl GetSize for AtomicI16 {}
#[cfg(get_size2_atomic_32)]
impl GetSize for AtomicI32 {}
#[cfg(get_size2_atomic_64)]
impl GetSize for AtomicI64 {}
#[cfg(get_size2_atomic_ptr)]
impl GetSize for AtomicIsize {}
#[cfg(get_size2_atomic_8)]
impl GetSize for AtomicU8 {}
#[cfg(get_size2_atomic_16)]
impl GetSize for AtomicU16 {}
#[cfg(get_size2_atomic_32)]
impl GetSize for AtomicU32 {}
#[cfg(get_size2_atomic_64)]
impl GetSize for AtomicU64 {}
#[cfg(get_size2_atomic_ptr)]
impl GetSize for AtomicUsize {}
impl GetSize for Ordering {}
impl GetSize for core::cmp::Ordering {}

impl GetSize for Infallible {}
impl<T: ?Sized> GetSize for PhantomData<T> {}
impl GetSize for PhantomPinned {}

impl GetSize for Duration {}

impl GetSize for IpAddr {}
impl GetSize for Ipv4Addr {}
impl GetSize for Ipv6Addr {}
impl GetSize for SocketAddr {}
impl GetSize for SocketAddrV4 {}
impl GetSize for SocketAddrV6 {}
