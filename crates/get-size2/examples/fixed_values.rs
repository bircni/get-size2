#![expect(dead_code, reason = "this is an example")]
use get_size2::GetSize;

/// An external type which does not implement `GetSize`, but always owns exactly 1 KiB on the
/// heap.
struct Buffer1024 {
    data: Box<[u8; 1024]>,
}

impl Buffer1024 {
    fn new() -> Self {
        Self {
            data: Box::new([0; 1024]),
        }
    }
}

#[derive(GetSize)]
struct TestStruct {
    id: u64,
    #[get_size(size = 1024)]
    buffer: Buffer1024,
}

fn main() {
    let test = TestStruct {
        id: 1,
        buffer: Buffer1024::new(),
    };

    assert_eq!(test.get_heap_size(), 1024, "TestStruct");
}
