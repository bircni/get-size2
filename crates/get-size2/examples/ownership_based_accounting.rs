use get_size2::GetSize;

#[derive(GetSize)]
struct Test<'a> {
    value: &'a String,
}

fn main() {
    let value = String::from("hello");

    // This string occupies 5 bytes at the heap, but a pointer is treated as not occupying
    // anything at the heap.
    assert_eq!(value.get_heap_size(), 5, "String");
    assert_eq!(GetSize::get_heap_size(&&value), 0, "Size for pointer"); // Fully qualified syntax

    // WARNING: Due to Rust's automatic dereferencing, calling the method on a reference
    // dereferences it to the original value, causing the borrowed bytes to be accounted for too.
    #[expect(
        clippy::needless_borrow,
        reason = "demonstrates the method call on a reference"
    )]
    let through_reference = (&value).get_heap_size();
    assert_eq!(through_reference, 5, "String");
    // The above gets rewritten by the compiler into:
    // let through_reference = value.get_heap_size();

    // Our derive macro uses fully qualified syntax, so auto-dereferencing does
    // not occur.
    let value = Test { value: &value };

    // The String is now only borrowed, leading to its heap bytes not being
    // accounted for.
    assert_eq!(value.get_heap_size(), 0, "Test");
}
