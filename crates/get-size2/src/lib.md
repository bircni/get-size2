Determine the size in bytes an object occupies inside RAM.

[`size_of`](core::mem::size_of) already reports how many bytes a value occupies on the stack. Applications like caches or memory budgets also need to know how many bytes a value owns on the *heap*, which is what the [`GetSize`] trait adds.

```sh
cargo add get-size2 --features derive
```

# Quick start

```rust
use get_size2::GetSize;

let value = String::from("Hello World!");

// The 12 bytes of the string data live on the heap.
assert_eq!(value.get_heap_size(), 12);
assert_eq!(value.get_size(), String::get_stack_size() + 12);

// Only the allocated capacity is accounted for, not the length.
let mut buffer = Vec::with_capacity(1024);
buffer.push(1u8);
assert_eq!(buffer.get_heap_size(), 1024);
```

These are the three methods you will usually call:

| Method | Returns |
| ------ | ------- |
| [`get_stack_size`](GetSize::get_stack_size) | The bytes occupied on the stack, by default [`size_of::<Self>()`](core::mem::size_of) |
| [`get_heap_size`](GetSize::get_heap_size) | The bytes this value owns on the heap |
| [`get_size`](GetSize::get_size) | The sum of both |

Each of the two measuring methods has a `_with_tracker` variant, [`get_heap_size_with_tracker`](GetSize::get_heap_size_with_tracker) being the one an implementation overrides if the type owns heap memory.

It is implemented for the primitives and for most types of [`core`], [`alloc`](https://doc.rust-lang.org/alloc/) and [`std`](https://doc.rust-lang.org/std/), for your own types via [the derive macro](#deriving-getsize), and for a number of popular third party types behind [feature flags](#feature-flags).

# Ownership based accounting

Only bytes *owned* by a value are accounted for. Borrowed bytes belong to their owner, so anything reached through a reference or a raw pointer counts as zero:

```rust
# #[cfg(feature = "derive")] fn main() {
use get_size2::GetSize;

#[derive(GetSize)]
struct Borrowing<'a> {
    value: &'a String,
}

let value = String::from("hello");
assert_eq!(value.get_heap_size(), 5);

// The struct only borrows the string, so its heap bytes are not counted.
let borrowing = Borrowing { value: &value };
assert_eq!(borrowing.get_heap_size(), 0);
# }
# #[cfg(not(feature = "derive"))] fn main() {}
```

Beware of auto-dereferencing when calling the method on a reference yourself, since the compiler will resolve it to the referenced value:

```rust
use get_size2::GetSize;

let value = String::from("hello");

assert_eq!((&value).get_heap_size(), 5); // Rewritten to `value.get_heap_size()`!
assert_eq!(GetSize::get_heap_size(&&value), 0); // Fully qualified syntax, no deref.
assert_eq!(get_size2::heap_size(&&value), 0); // Or use the free function.
```

The derive macro always uses fully qualified syntax, so derived implementations are not affected.

Shared ownership is the one exception to the borrowing rule: an `Rc` or `Arc` genuinely owns its allocation, so its contents *are* counted, including the two reference counters and the stack bytes of the value stored next to them.

```rust
use get_size2::GetSize;
use std::sync::Arc;

let value = Arc::new(String::from("hello"));
let counters = 2 * size_of::<usize>();
assert_eq!(value.get_heap_size(), counters + String::get_stack_size() + 5);
```

# Tracking shared ownership

Because shared ownership is counted, a structure holding several handles to the *same* allocation would account for it more than once. A [`GetSizeTracker`] prevents that by remembering which addresses it has already seen. [`get_heap_size`](GetSize::get_heap_size) and [`get_size`](GetSize::get_size) start a fresh [`DefaultTracker`] on every call, so sharing *inside* the measured value is deduplicated without any further setup:

```rust
use get_size2::{GetSize, NoTracker, StandardTracker};
use std::sync::Arc;

let shared = Arc::new(String::from("hello"));
let pair = (Arc::clone(&shared), Arc::clone(&shared));

let single = 2 * size_of::<usize>() + String::get_stack_size() + 5;

// The shared allocation is only counted once.
assert_eq!(pair.get_heap_size(), single);

// Pass your own tracker to deduplicate across several calls.
let (size, tracker) = pair.get_heap_size_with_tracker(StandardTracker::new());
assert_eq!(size, single);
let (size, _tracker) = shared.get_heap_size_with_tracker(tracker);
assert_eq!(size, 0);

// A `NoTracker` answering `true` accounts for every handle instead.
let (size, _tracker) = pair.get_heap_size_with_tracker(NoTracker::new(true));
assert_eq!(size, 2 * single);
```

Do not measure a value which may contain a reference cycle of `Rc` or `Arc` handles with a [`NoTracker`] answering `true`: only a tracker which remembers what it has seen ends the measurement of a cycle, any other recurses until the stack overflows. `NoTracker::default()` answers `false`, which counts no handle at all.

Derived implementations pass the tracker through every field they measure themselves, so the same holds for your own types. A field measured by a `size_fn` helper is the exception, as the helper receives no tracker:

```rust
# #[cfg(feature = "derive")] fn main() {
use get_size2::GetSize;
use std::sync::Arc;

#[derive(GetSize)]
struct Shared {
    first: Arc<String>,
    second: Arc<String>,
}

let shared = Arc::new(String::from("hello"));
let value = Shared {
    first: Arc::clone(&shared),
    second: Arc::clone(&shared),
};

assert_eq!(value.get_heap_size(), 2 * size_of::<usize>() + String::get_stack_size() + 5);
# }
# #[cfg(not(feature = "derive"))] fn main() {}
```

Three trackers ship with this crate:

| Tracker | Behavior |
| ------- | -------- |
| [`StandardTracker`] | Remembers every address it has seen. Requires the `alloc` feature. |
| [`NoTracker`] | Tracks nothing and always returns the same answer. |
| [`DefaultTracker`] | Alias for the tracker used by [`get_heap_size`](GetSize::get_heap_size): [`StandardTracker`] with `alloc`, [`NoTracker`] without. |

[`GetSizeTracker`] is also implemented for `&mut T`, `Box<T>`, `Mutex<T>`, `RwLock<T>`, `Arc<Mutex<T>>` and `Arc<RwLock<T>>` of any tracker, so a single tracker can be reused across calls or shared between threads. Implement the trait yourself if you need different bookkeeping.

# Deriving `GetSize`

Enable the `derive` feature and add `#[derive(GetSize)]` to your struct or enum. The generated implementation sums up the heap size of every field:

```rust
# #[cfg(feature = "derive")] fn main() {
use get_size2::GetSize;

#[derive(GetSize)]
struct Data {
    name: String,
    id: u64,
}

let data = Data { name: "Adam".into(), id: 1 };
assert_eq!(data.get_heap_size(), 4);
# }
# #[cfg(not(feature = "derive"))] fn main() {}
```

Fields whose type does not implement [`GetSize`] can be ignored, given a fixed size, or measured by a helper function using the `#[get_size(...)]` attribute. See the [`get-size-derive2` documentation](https://docs.rs/get-size-derive2) for the full attribute reference. Unions are not supported, and the measured fields of a `#[repr(packed)]` struct have to be `Copy`.

# Implementing `GetSize` manually

Only [`get_heap_size_with_tracker`](GetSize::get_heap_size_with_tracker) needs to be implemented; the other methods have suitable default implementations. The default returns `0`, which is already correct for any type that does not own heap memory.

```rust
use get_size2::{GetSize, GetSizeTracker};

struct Buffer {
    data: Vec<u8>,
    len: usize,
}

impl GetSize for Buffer {
    fn get_heap_size_with_tracker<T: GetSizeTracker>(&self, tracker: T) -> (usize, T) {
        // Pass the tracker on so shared ownership deeper in the structure stays deduplicated.
        self.data.get_heap_size_with_tracker(tracker)
    }
}

let buffer = Buffer { data: Vec::with_capacity(64), len: 0 };
assert_eq!(buffer.get_heap_size(), 64);
```

# Feature flags

## `no_std` support

This crate is `#![no_std]`. Which standard library implementations are available is controlled by two features, both enabled by the `std` default feature:

| Feature | Implemented types |
| ------- | ----------------- |
| _(none)_ | [`core`] types, like the primitives, the atomics the target provides, [`Option`], [`Result`], ranges, tuples, arrays, references, raw pointers, `NonNull`, `PhantomData`, cells (`Cell` of a `Copy` type, `OnceCell`, `RefCell`), wrappers (`Wrapping`, `Saturating`, `Reverse`, `ManuallyDrop`, `Bound`, `Pin` of a reference) and the IP and socket addresses of [`core::net`] |
| `alloc` | [`alloc`](https://doc.rust-lang.org/alloc/) types, like [`Vec`](https://doc.rust-lang.org/alloc/vec/struct.Vec.html), [`String`](https://doc.rust-lang.org/alloc/string/struct.String.html), [`Box`](https://doc.rust-lang.org/alloc/boxed/struct.Box.html), `Rc` and `Arc`, including their weak forms, their pinned forms for sized targets, `Box<[T]>`, and `Box`, `Rc` and `Arc` of `str` and `CStr` |
| `std` | Types only provided by [`std`](https://doc.rust-lang.org/std/), like [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html), [`PathBuf`](https://doc.rust-lang.org/std/path/struct.PathBuf.html), `Box`, `Rc` and `Arc` of `Path` and `OsStr`, or `Mutex` |

To build for a `no_std` target, disable the default features:

```sh
cargo add get-size2 --no-default-features --features alloc,derive
```

Without `alloc` there is nothing to allocate the set of seen addresses with, so [`StandardTracker`] is unavailable and [`DefaultTracker`] falls back to [`NoTracker`]. That is sufficient, because there is no shared ownership type to track in the first place.

## Integrations

Each of these features implements [`GetSize`] for the types of the respective crate:

| Feature | Types | Needs `std` |
| ------- | ----- | ----------- |
| `arcstr` | `ArcStr`, `Substr` | |
| `bytes` | `Bytes`, `BytesMut` | |
| `chrono` | `NaiveDate`, `NaiveTime`, `NaiveDateTime`, `DateTime`, `TimeDelta`, `Month`, `Weekday`, `Utc`, `FixedOffset` | |
| `chrono-tz` | `Tz`, `TzOffset` | |
| `compact-str` | `CompactString` | |
| `dashmap` | `DashMap`, `DashSet` | yes |
| `half` | `f16`, `bf16` | |
| `hashbrown` | `HashMap`, `HashSet`, `HashTable` | |
| `indexmap` | `IndexMap`, `IndexSet` | |
| `ordermap` | `OrderMap`, `OrderSet` | |
| `orx-concurrent-vec` | `ConcurrentVec` | |
| `parking-lot` (or `parking_lot`) | `Mutex`, `FairMutex`, `ReentrantMutex`, `RwLock`; `Mutex` and `RwLock` also as trackers | yes |
| `portable-atomic` | `AtomicBool`, `AtomicPtr` and the `portable_atomic` integer atomics | |
| `portable-atomic-critical-section` | Enables `portable-atomic` with its `critical-section` feature, for the 64 and 128 bit atomics on targets without atomic compare-and-swap | |
| `roaring` | `RoaringBitmap`, `RoaringTreemap` | |
| `smallvec` | `SmallVec` | |
| `thin-vec` | `ThinVec` | |
| `url` | `Url` | |
| `uuid` | `Uuid` | |

On most targets without atomic compare-and-swap, like `thumbv6m`, `portable-atomic` only provides its 64 and 128 bit atomics once it is told how to disable interrupts, and on the few which cannot even load and store atomically, like `thumbv4t`, it provides none at all until then. [`GetSize`] is implemented for exactly the types `portable-atomic` provides, whichever way it was told: through the `portable-atomic-critical-section` feature of this crate, through the `critical-section` or `unsafe-assume-single-core` feature of `portable-atomic` enabled by any crate, or through the `portable_atomic_unsafe_assume_single_core` cfg.

Features marked as needing `std` enable it implicitly. `all-features-no-std` is a convenience pack activating everything which works without `std`, that is every feature except `dashmap`, `parking-lot` (and its alias `parking_lot`) and the target specific `portable-atomic-critical-section`.

The `arcstr` feature enables `alloc` so shared strings can be deduplicated by the default tracker. The heap size includes the shared allocation header. Static `ArcStr` literals have no heap size. A `Substr` keeps the entire parent string alive, so the parent's full heap size is counted, with shared parents tracked once. `Uuid` is stored entirely on the stack and has no heap size. Every `Bytes` handle is counted with the bytes it can reach: neither a buffer shared by several handles nor one borrowed from a `'static` slice can be identified through its public API. Nor can the spare capacity of the buffer it was made from, like a `Vec` with spare capacity or a frozen `BytesMut`, which is therefore not counted. A `Url` is counted with the length of its serialization, as the spare capacity of the string holding it cannot be seen either.

# Accuracy

The reported sizes are a best effort based on the public API of the measured types:

- Unused capacity is counted where the type exposes it, since it is allocated. `Bytes` and `Url` do not expose theirs, see above. Small string and small vector optimizations are respected, so inline data is not double counted.
- The bookkeeping stored inside an allocation is counted where its layout is known: the reference counters of `Rc` and `Arc`, the links of a `LinkedList` node, the capacity a large `CompactString` stores in front of its data on 32-bit targets, and the control bytes and spare buckets of hash tables. The standard library and `indexmap` do not expose the size of their hash tables, so it is estimated from their capacity and the layout of the underlying `hashbrown` table. That is exact for a table which never had an entry removed; a removal may leave a tombstone behind, which lowers the reported capacity without shrinking the allocation, so the estimate is then too low, down to zero in the worst case. For `indexmap` and `ordermap` this affects the storage of the entries as well.
- Not counted, so that results are usually a lower bound on what the allocator actually reserved:
  - allocator bookkeeping and padding between allocations,
  - the node overhead of `BTreeMap` and `BTreeSet` (spare key and value slots, parent links and child edges),
  - the shard array of a `DashMap`, and the control bytes and spare buckets of its shard tables,
  - the list of fragments backing a `ConcurrentVec`,
  - the allocation an `Rc` or `Arc` keeps alive for its `Weak` handles once its last strong handle is gone, as a `Weak` does not own the value,
  - the operating system lock which `std` allocates for a `Mutex` or `RwLock` on its first use on pthread based targets like macOS (measuring a never locked `Mutex` may therefore allocate it),
  - the directory handle and root path `std::fs::ReadDir` and `DirEntry` share, and on Unix the copy of the file name a `DirEntry` holds.
- The exceptions to the lower bound are a `Bytes` buffer which is shared or `'static`, the estimated entry size of `indexmap` and `ordermap` collections, and an empty `Arc<str>` or `Arc<[T]>` made by `Default`, which points at a static instead of an allocation, but is counted with its reference counters.
- A `RoaringBitmap` is measured through its container statistics: bitset and array containers are exact, while the spare capacity of run containers and the list of containers itself are not counted. That list outweighs the containers of a very sparse bitmap.
- Values behind a raw pointer are not counted, since ownership cannot be determined.
- A locking type ([`Mutex`](https://doc.rust-lang.org/std/sync/struct.Mutex.html), [`RwLock`](https://doc.rust-lang.org/std/sync/struct.RwLock.html), `RefCell`) is measured by reading its content. A poisoned lock is measured anyway, while an already mutably borrowed `RefCell` is reported as `0` instead of panicking. Measuring a `Mutex` or `RwLock` waits for the lock, so do not measure one the calling thread itself holds. A `parking_lot::ReentrantMutex` is the exception, since its holder may lock it again. A `ManuallyDrop` is measured as the owner of a live value.

<!-- A plain link, since `StandardTracker` only exists with the `alloc` feature. -->
[`StandardTracker`]: struct.StandardTracker.html
