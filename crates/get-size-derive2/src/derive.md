Derives the [`GetSize`] trait for structs and enums.

Available through the `derive` feature of [`get-size2`](https://docs.rs/get-size2):

```sh
cargo add get-size2 --features derive
```

The generated implementation measures the heap size of every field and sums up the results, which means every field type must implement [`GetSize`] as well, unless it is handled by one of the [attributes](#attributes) below. Shared ownership is deduplicated, since the generated implementation threads the tracker through every field it measures itself. A `size_fn` helper receives no tracker, see [below](#using-a-helper-function).

Unions are not supported and produce a compile error. The fields of a `#[repr(packed)]` struct may be unaligned, so, like the derives of the standard library, the generated code copies every field it reads before measuring it. Such fields have to be `Copy`, give any other one `ignore` or `size`.

# Examples

Structs, tuple structs and enums are all supported:

```rust
use get_size2::GetSize;

#[derive(GetSize)]
struct Data {
    name: String,
    id: u64,
}

#[derive(GetSize)]
struct Wrapper(String);

#[derive(GetSize)]
enum Message {
    Empty,
    Text(String),
    Pair { left: String, right: String },
}

#[derive(GetSize)]
enum Level {
    Low = 0,
    High = 1,
}

let data = Data { name: "Hello".into(), id: 123 };
assert_eq!(data.get_heap_size(), 5);

assert_eq!(Wrapper("Hello".into()).get_heap_size(), 5);

assert_eq!(Message::Empty.get_heap_size(), 0);
assert_eq!(Message::Text("Hello".into()).get_heap_size(), 5);
assert_eq!(
    Message::Pair { left: "Hello".into(), right: "world".into() }.get_heap_size(),
    5 + 5
);

assert_eq!(Level::High.get_heap_size(), 0);
```

Generics work too. The generated implementation requires every generic type to implement [`GetSize`], which [can be changed](#ignoring-generic-types):

```rust
use get_size2::GetSize;

#[derive(GetSize)]
struct Pair<A, B> {
    first: A,
    second: B,
}

let pair: Pair<String, u64> = Pair { first: "Hello".into(), second: 123 };
assert_eq!(pair.get_heap_size(), 5);
```

# Borrowed fields

Fields holding a reference or a raw pointer need no attribute, but they always contribute `0`, no matter how much the target allocates. Borrowed bytes belong to whoever owns them, so counting them here would report them twice. This holds for every reference, including those to unsized targets such as `&str`, `&[T]` and `&dyn Trait`:

```rust
use get_size2::GetSize;

#[derive(GetSize)]
struct Borrowing<'a> {
    id: u64,
    name: &'a str,
    values: &'a [String],
}

let name = String::from("Hello");
let values = vec![String::from("world")];

let borrowing = Borrowing { id: 1, name: &name, values: &values };

// The 5 and 5 bytes belong to `name` and `values`, so this struct owns nothing.
assert_eq!(borrowing.get_heap_size(), 0);
```

Use `size_fn` for the rare case of a struct which is effectively the owner of the data it points at, for example after leaking an allocation or when the target lives in an arena:

```rust
use get_size2::GetSize;

#[derive(GetSize)]
struct Owning {
    #[get_size(size_fn = str_len)]
    leaked: &'static str,
}

// The generated code passes a reference to the field, hence the double reference.
fn str_len(value: &&'static str) -> usize {
    value.len()
}

let owning = Owning { leaked: String::from("Hello").leak() };
assert_eq!(owning.get_heap_size(), 5);
```

# Attributes

If a field's type does not implement [`GetSize`], the `#[get_size(...)]` attribute offers three ways out, plus a struct or enum level escape hatch for generics:

| Attribute | Position | Effect |
| --------- | -------- | ------ |
| `#[get_size(ignore)]` | Field | Skips the field, contributing `0` |
| `#[get_size(size = 1024)]` | Field | Accounts the field with a fixed number of bytes |
| `#[get_size(size_fn = my_helper)]` | Field | Calls `my_helper(&field)` to determine the heap size, a path like `helpers::my_helper` works as well |
| `#[get_size(ignore(A, B))]` | Struct or enum | Drops the [`GetSize`] bound on the listed generic types. Also accepted on a variant, where it applies to the whole enum |

The three field attributes work on the fields of structs, of tuple structs and of enum variants alike.

A few equivalent spellings are accepted as well, which comes in handy for generated code:

- Every value may be given in parentheses instead of after an `=`, like `size(1024)`, `size_fn(my_helper)` or `ignore(true)`.
- `ignore = true` and `ignore(true)` are the same as `ignore`, while `ignore = false` and `ignore(false)` measure the field as usual.
- The number of bytes of `size` may carry a `usize` suffix, like `size = 1024usize`.
- A bare `#[get_size]` or an empty `#[get_size()]` asks for nothing, and so does an empty `ignore()` list on a struct or enum.

## Ignoring fields

The idiomatic use is a shared allocation which is already accounted for elsewhere, when the [tracker](https://docs.rs/get-size2/latest/get_size2/trait.GetSizeTracker.html) based deduplication is not what you want:

```rust
use std::sync::Arc;
use get_size2::GetSize;

#[derive(GetSize)]
struct PrimaryStore {
    id: u64,
    shared_data: Arc<Vec<u8>>,
}

#[derive(GetSize)]
struct SecondaryStore {
    id: u64,
    #[get_size(ignore)]
    shared_data: Arc<Vec<u8>>,
}

let shared_data = Arc::new(Vec::with_capacity(1024));

let primary = PrimaryStore { id: 1, shared_data: Arc::clone(&shared_data) };
let secondary = SecondaryStore { id: 2, shared_data };

// The `Arc` also stores its two reference counters and the `Vec`'s stack data on the heap.
let counters = 2 * size_of::<usize>();
assert_eq!(primary.get_heap_size(), counters + Vec::<u8>::get_stack_size() + 1024);
assert_eq!(secondary.get_heap_size(), 0);
```

It also works as a band aid for a field whose type does not implement [`GetSize`], but the result will then be too low unless that type really owns no heap memory. Prefer `size` or `size_fn` in that case.

```rust
use get_size2::GetSize;

// Does not implement GetSize!
struct External {
    value: String,
}

#[derive(GetSize)]
struct Data {
    name: String,
    #[get_size(ignore)]
    external: External,
}

let data = Data {
    name: "Adam".into(),
    external: External { value: "Hello world!".into() },
};

// The 12 bytes owned by `external` are missing from the result.
assert_eq!(data.get_heap_size(), 4);
```

## Returning a fixed size

For external types which always allocate the same number of bytes:

```rust
use get_size2::GetSize;
# struct Buffer1024 {}
#
# impl Buffer1024 {
#   fn new() -> Self {
#      Self {}
#   }
# }

#[derive(GetSize)]
struct Data {
    id: u64,
    #[get_size(size = 1024)]
    buffer: Buffer1024, // Always allocates exactly 1KB on the heap.
}

let data = Data { id: 1, buffer: Buffer1024::new() };
assert_eq!(data.get_heap_size(), 1024);
```

## Using a helper function

If the heap size of an external type can be derived from its public API, `size_fn` names a function to call. It is called with a reference to the field only, without the tracker, so an `Rc` or `Arc` the helper measures is not deduplicated against the other fields. Unlike in other crates the function is given directly as a name or a path like `helpers::my_helper`, not as a string. This is particularly useful for a helper which is generic over a trait, and covers several types at once.

Alternatively, wrap the type in a newtype and implement [`GetSize`] for that.

```rust
use get_size2::GetSize;
# type ExternalVecAlike<T> = Vec<T>;

#[derive(GetSize)]
struct Data {
    id: u64,
    #[get_size(size_fn = vec_alike_helper)]
    buffer: ExternalVecAlike<u8>,
}

// NOTE: We assume that slice.len() == slice.capacity()
fn vec_alike_helper<V, T>(slice: &V) -> usize
where
    V: AsRef<[T]>,
{
    std::mem::size_of::<T>() * slice.as_ref().len()
}

let data = Data { id: 1, buffer: vec![0u8; 512].into() };
assert_eq!(data.get_heap_size(), 512);
```

## Ignoring generic types

A generic used only by ignored or helper handled fields still gets a [`GetSize`] bound, which would make the implementation unusable. List those generics in a struct level `ignore` to drop their bounds:

```rust
use get_size2::GetSize;

#[derive(GetSize)]
#[get_size(ignore(B, C, D))]
struct Data<A, B, C, D> {
    value1: A,
    #[get_size(size = 100)]
    value2: B,
    #[get_size(size_fn = helper)]
    value3: C,
    #[get_size(ignore)]
    value4: D,
}

// Does not implement GetSize.
struct NoGetSize {}

fn helper<C>(_value: &C) -> usize {
    50
}

let data: Data<String, NoGetSize, NoGetSize, u64> = Data {
    value1: "Hello".into(),
    value2: NoGetSize {},
    value3: NoGetSize {},
    value4: 123,
};

assert_eq!(data.get_heap_size(), 5 + 100 + 50);
```

# Errors

The macro reports a compile error when it is used on a union, when a field is given more than one of `size`, `size_fn` and `ignore`, or when an attribute key is not one of `size`, `size_fn` and `ignore`, or its value is not one of the spellings listed above. A field whose type does not implement [`GetSize`] and which is not covered by an attribute also fails to compile.

Names starting with `__get_size_` are reserved for the generated code. A constant, a static, a unit or tuple struct, an enum variant imported by name or a const generic parameter named like that clashes with it when it is in the scope of the deriving type. The generic parameter `__GetSizeTracker` of the generated method is reserved as well, so the deriving type cannot have a generic parameter of that name.

The generated code refers to the trait crate as `::get_size2`, hidden items included. A crate which depends on it under another name has to bring it back with `extern crate other_name as get_size2;` in its crate root (`lib.rs` or `main.rs`), since only there it adds to the names `::` paths start from.

The field attributes are rejected on a struct, an enum or a variant, where they would have no effect:

```rust,compile_fail
use get_size2::GetSize;

#[derive(GetSize)]
#[get_size(ignore)] // error: only `ignore(...)` with a list of generic parameters is supported here
struct Wrapper {
    value: String,
}
```

A name listed in a struct or enum level `ignore` has to be one of the generic parameters, so a typo does not go unnoticed:

```rust,compile_fail
use get_size2::GetSize;

#[derive(GetSize)]
#[get_size(ignore(U))] // error: `U` is not a generic type parameter of `Wrapper`
struct Wrapper<T> {
    #[get_size(ignore)]
    value: T,
}
```

[`GetSize`]: https://docs.rs/get-size2/latest/get_size2/trait.GetSize.html
