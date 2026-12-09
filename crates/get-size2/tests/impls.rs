//! Unit tests of the implementations, the derive macro and the trackers.

#![expect(dead_code, clippy::unwrap_used, reason = "This is a test module")]

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
use std::ffi::{CStr, CString, OsStr, OsString};
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak as RcWeak};
use std::sync::{Arc, Mutex, OnceLock, RwLock, Weak as ArcWeak};

use get_size2::*;

/// The strong and the weak reference counter stored in front of the value of an `Rc`/`Arc`.
const RC_HEADER: usize = 2 * size_of::<usize>();

/// The allocation size of an `Rc<[u8]>`/`Rc<str>` holding `len` bytes, including its padding.
const fn rc_bytes_size(len: usize) -> usize {
    (RC_HEADER + len).next_multiple_of(align_of::<usize>())
}

#[derive(GetSize)]
pub struct TestStruct {
    value1: String,
    value2: u64,
}

#[test]
fn derive_struct() {
    let test = TestStruct {
        value1: "Hello".into(),
        value2: 123,
    };

    assert_eq!(test.get_heap_size(), 5);
}

#[derive(GetSize)]
pub struct TestStructGenerics<A, B> {
    value1: A,
    value2: B,
}

#[test]
fn derive_struct_with_generics() {
    let test: TestStructGenerics<String, u64> = TestStructGenerics {
        value1: "Hello".into(),
        value2: 123,
    };

    assert_eq!(test.get_heap_size(), 5);
}

#[derive(GetSize)]
#[get_size(ignore(B, C))]
struct TestStructGenericsIgnore<A, B, C> {
    value1: A,
    #[get_size(ignore)]
    value2: B,
    #[get_size(ignore)]
    value3: C,
}

struct TestStructNoGetSize {
    value: String,
}

#[test]
fn derive_struct_with_generics_and_ignore() {
    let no_impl = TestStructNoGetSize {
        value: "World!".into(),
    };

    let test: TestStructGenericsIgnore<String, u64, TestStructNoGetSize> =
        TestStructGenericsIgnore {
            value1: "Hello".into(),
            value2: 123,
            value3: no_impl,
        };

    assert_eq!(test.get_heap_size(), 5);
}

#[derive(GetSize)]
#[get_size(ignore(B, C))]
struct TestStructHelpers<A, B, C> {
    value1: A,
    #[get_size(size = 100)]
    value2: B,
    #[get_size(size_fn = get_size_helper)]
    value3: C,
}

const fn get_size_helper<C>(_value: &C) -> usize {
    50
}

#[test]
fn derive_struct_with_generics_and_helpers() {
    let no_impl = TestStructNoGetSize {
        value: "World!".into(),
    };

    let test: TestStructHelpers<String, u64, TestStructNoGetSize> = TestStructHelpers {
        value1: "Hello".into(),
        value2: 123,
        value3: no_impl,
    };

    assert_eq!(test.get_heap_size(), 5 + 100 + 50);
}

#[derive(GetSize)]
pub struct TestStructGenericsLifetimes<'a, A, B> {
    value1: A,
    value2: &'a B,
}

#[test]
fn derive_struct_with_generics_and_lifetimes() {
    let value = 123u64;

    let test: TestStructGenericsLifetimes<'_, String, u64> = TestStructGenericsLifetimes {
        value1: "Hello".into(),
        value2: &value,
    };

    assert_eq!(test.get_heap_size(), 5);
}

#[derive(GetSize)]
pub enum TestEnum {
    Variant1(u8, u16, u32),
    Variant2(String),
    Variant3(i64, Vec<u16>),
    Variant4(String, i32, Vec<u32>, bool, &'static str),
    Variant5(f64, TestStruct),
    Variant6,
    Variant7 { x: String, y: String },
}

#[test]
fn derive_enum() {
    let test = TestEnum::Variant1(1, 2, 3);
    assert_eq!(test.get_heap_size(), 0);

    let test = TestEnum::Variant2("Hello".into());
    assert_eq!(test.get_heap_size(), 5);

    let test = TestEnum::Variant3(-12, vec![1, 2, 3]);
    assert_eq!(test.get_heap_size(), 6);

    let s: String = "Test".into();
    assert_eq!(s.get_heap_size(), 4);
    let v = vec![1, 2, 3, 4];
    assert_eq!(v.get_heap_size(), 16);
    let test = TestEnum::Variant4(s, -123, v, false, "Hello world!");
    assert_eq!(test.get_heap_size(), 4 + 16);

    let test_struct = TestStruct {
        value1: "Hello world".into(),
        value2: 123,
    };

    let test = TestEnum::Variant5(12.34, test_struct);
    assert_eq!(test.get_heap_size(), 11);

    let test = TestEnum::Variant6;
    assert_eq!(test.get_heap_size(), 0);

    let test = TestEnum::Variant7 {
        x: "Hello".into(),
        y: "world".into(),
    };
    assert_eq!(test.get_heap_size(), 5 + 5);
}

#[derive(GetSize)]
pub enum TestEnumGenerics<'a, A, B, C> {
    Variant1(A),
    Variant2(B),
    Variant3(&'a C),
}

#[test]
fn derive_enum_generics() {
    let test: TestEnumGenerics<'_, u64, String, TestStruct> = TestEnumGenerics::Variant1(123);
    assert_eq!(test.get_heap_size(), 0);

    let test: TestEnumGenerics<'_, u64, String, TestStruct> =
        TestEnumGenerics::Variant2("Hello".into());
    assert_eq!(test.get_heap_size(), 5);

    let test_struct = TestStruct {
        value1: "Hello world".into(),
        value2: 123,
    };

    let test: TestEnumGenerics<'_, u64, String, TestStruct> =
        TestEnumGenerics::Variant3(&test_struct);
    assert_eq!(test.get_heap_size(), 0);
}

const MINIMAL_NODE_SIZE: usize = 3;

#[derive(Clone, GetSize)]
enum Node<T>
where
    T: Default,
{
    Block(T),
    Blocks(Box<[T; MINIMAL_NODE_SIZE * MINIMAL_NODE_SIZE * MINIMAL_NODE_SIZE]>),
    Nodes(Box<[Self; 8]>),
}

#[test]
fn derive_enum_generics_issue1() {
    let test: Node<String> = Node::Block("test".into());
    assert_eq!(test.get_heap_size(), 4);

    let test: Node<u64> = Node::Blocks(Box::new([123; 27]));
    assert_eq!(test.get_heap_size(), 8 * 27);

    let t1: Node<u64> = Node::Block(123);
    let t2 = t1.clone();
    let t3 = t1.clone();
    let t4 = t1.clone();
    let t5 = t1.clone();
    let t6 = t1.clone();
    let t7 = t1.clone();
    let t8 = t1.clone();
    let test: Node<u64> = Node::Nodes(Box::new([t1, t2, t3, t4, t5, t6, t7, t8]));
    assert_eq!(test.get_heap_size(), 8 * size_of::<Node<u64>>());
}

#[derive(GetSize)]
pub enum TestEnum2 {
    Zero = 0,
    One = 1,
    Two = 2,
}

#[test]
fn derive_enum_c_style() {
    assert_eq!(TestEnum2::Zero.get_heap_size(), 0);
    assert_eq!(TestEnum2::One.get_heap_size(), 0);
    assert_eq!(TestEnum2::Two.get_heap_size(), 0);
}

#[derive(GetSize)]
pub struct TestNewType(u64);

#[test]
fn derive_newtype() {
    let test = TestNewType(0);
    assert_eq!(u64::get_stack_size(), test.get_size());
}

#[test]
fn tracker() {
    #[derive(GetSize, Clone)]
    struct RcWrapper(Rc<i32>);

    let shared = RcWrapper(Rc::new(5));

    let (size, _) =
        (shared.clone(), shared.clone()).get_heap_size_with_tracker(StandardTracker::new());
    assert_eq!(size, shared.get_heap_size());

    let vec = vec![shared.clone(); 100];
    let (size, _) = vec.get_heap_size_with_tracker(StandardTracker::new());
    assert_eq!(size, (size_of::<Rc<i32>>() * 100) + shared.get_heap_size());
}

#[test]
fn derive_newtype_attributes() {
    // An attribute handled field must not shift the position of the following tuple fields.
    #[derive(GetSize)]
    struct Ignored(#[get_size(ignore)] String, String);

    #[derive(GetSize)]
    struct Fixed(#[get_size(size = 1024)] String, String);

    #[derive(GetSize)]
    struct Helper(#[get_size(size_fn = helper)] String, String);

    fn helper(_value: &String) -> usize {
        7
    }

    assert_eq!(Ignored("aaaa".into(), "bb".into()).get_heap_size(), 2);
    assert_eq!(Fixed("aaaa".into(), "bb".into()).get_heap_size(), 1024 + 2);
    assert_eq!(Helper("aaaa".into(), "bb".into()).get_heap_size(), 7 + 2);
}

#[test]
fn derive_enum_variant_attributes() {
    // The field attributes have to be honored on enum variants as well, on unnamed and on named
    // fields alike, instead of being silently discarded.
    #[derive(GetSize)]
    enum Unnamed {
        Ignored(#[get_size(ignore)] String, String),
        Fixed(#[get_size(size = 1024)] String, String),
        Helper(#[get_size(size_fn = helper)] String, String),
    }

    #[derive(GetSize)]
    enum Named {
        Ignored {
            #[get_size(ignore)]
            first: String,
            second: String,
        },
        Fixed {
            #[get_size(size = 1024)]
            first: String,
            second: String,
        },
        Helper {
            #[get_size(size_fn = helper)]
            first: String,
            second: String,
        },
    }

    fn helper(_value: &String) -> usize {
        7
    }

    assert_eq!(
        Unnamed::Ignored("aaaa".into(), "bb".into()).get_heap_size(),
        2
    );
    assert_eq!(
        Unnamed::Fixed("aaaa".into(), "bb".into()).get_heap_size(),
        1024 + 2
    );
    assert_eq!(
        Unnamed::Helper("aaaa".into(), "bb".into()).get_heap_size(),
        7 + 2
    );

    assert_eq!(
        Named::Ignored {
            first: "aaaa".into(),
            second: "bb".into()
        }
        .get_heap_size(),
        2
    );
    assert_eq!(
        Named::Fixed {
            first: "aaaa".into(),
            second: "bb".into()
        }
        .get_heap_size(),
        1024 + 2
    );
    assert_eq!(
        Named::Helper {
            first: "aaaa".into(),
            second: "bb".into()
        }
        .get_heap_size(),
        7 + 2
    );
}

#[test]
fn default_tracker() {
    // `get_heap_size` starts a fresh `get_size2::default_tracker()`, which must deduplicate
    // shared ownership.
    #[derive(GetSize)]
    struct Shared {
        first: Rc<String>,
        second: Rc<String>,
    }

    let shared = Rc::new(String::from("hello"));
    let value = Shared {
        first: Rc::clone(&shared),
        second: Rc::clone(&shared),
    };

    assert_eq!(value.get_heap_size(), RC_HEADER + size_of::<String>() + 5);

    let mut tracker = get_size2::default_tracker();
    assert!(tracker.track(Rc::as_ptr(&shared)));
    assert!(!tracker.track(Rc::as_ptr(&shared)));
}

#[test]
fn boxed_slice() {
    let boxed = vec![1u8; 10].into_boxed_slice();
    assert_eq!(boxed.get_heap_size(), size_of::<u8>() * boxed.len());

    let boxed = vec![1u32; 10].into_boxed_slice();
    assert_eq!(boxed.get_heap_size(), size_of::<u32>() * boxed.len());

    let boxed = vec![&1u8; 10].into_boxed_slice();
    assert_eq!(boxed.get_heap_size(), size_of::<&u8>() * boxed.len());

    let rc = Rc::<[u8]>::from([1u8; 10]);
    assert_eq!(rc.get_heap_size(), rc_bytes_size(rc.len()));

    let arc = Arc::<[u8]>::from([1u8; 10]);
    assert_eq!(arc.get_heap_size(), rc_bytes_size(arc.len()));

    let rc_slice = Rc::<[String]>::from([String::from("hello"), String::from("world")]);
    let (size, _) = (Rc::clone(&rc_slice), Rc::clone(&rc_slice))
        .get_heap_size_with_tracker(StandardTracker::new());
    assert_eq!(size, rc_slice.get_heap_size());

    let arc_slice = Arc::<[String]>::from([String::from("hello"), String::from("world")]);
    let (size, _) = (Arc::clone(&arc_slice), Arc::clone(&arc_slice))
        .get_heap_size_with_tracker(StandardTracker::new());
    assert_eq!(size, arc_slice.get_heap_size());
}

#[test]
fn boxed_str() {
    let boxed: Box<str> = "a".to_owned().into();
    assert_eq!(boxed.get_heap_size(), size_of::<u8>() * boxed.len());

    let rc: Rc<str> = "a".to_owned().into();
    assert_eq!(rc.get_heap_size(), rc_bytes_size(rc.len()));

    let (size, _) =
        (Rc::clone(&rc), Rc::clone(&rc)).get_heap_size_with_tracker(StandardTracker::new());
    assert_eq!(size, rc.get_heap_size());

    let arc: Arc<str> = "a".to_owned().into();
    assert_eq!(arc.get_heap_size(), rc_bytes_size(arc.len()));

    let (size, _) =
        (Arc::clone(&arc), Arc::clone(&arc)).get_heap_size_with_tracker(StandardTracker::new());
    assert_eq!(size, arc.get_heap_size());
}

#[test]
fn cow() {
    use std::borrow::Cow;

    let cow: Cow<'_, str> = Cow::Borrowed("Hello world");
    assert_eq!(cow.get_heap_size(), 0);

    let cow: Cow<'_, str> = Cow::Owned("Hello world".into());
    assert_eq!(cow.get_heap_size(), 11);
}

#[test]
fn once_lock() {
    let lock: OnceLock<String> = OnceLock::new();
    assert_eq!(lock.get_heap_size(), 0);

    let lock_filled: OnceLock<String> = {
        let l = OnceLock::new();
        l.set(String::from("HalloTest")).unwrap();
        l
    };
    assert_eq!(
        lock_filled.get_heap_size(),
        lock_filled.get().unwrap().capacity()
    );
}

#[test]
fn derive_enum_with_unit_variants() {
    #[derive(GetSize)]
    enum Enum {
        A {
            #[get_size(ignore)]
            b: B,
        },
    }

    struct B;
}

#[test]
fn derive_ignore_attribute_on_enum_field() {
    #[derive(GetSize)]
    enum WithIgnore {
        A {
            #[get_size(ignore)]
            data: Vec<u8>,
        },
    }

    #[derive(GetSize)]
    enum WithoutIgnore {
        A { data: Vec<u8> },
    }

    let heap_vec = vec![0u8; 100];
    let with = WithIgnore::A {
        data: heap_vec.clone(),
    };
    let without = WithoutIgnore::A { data: heap_vec };

    let size_with_ignore = with.get_heap_size();
    let size_without_ignore = without.get_heap_size();

    assert!(size_with_ignore < size_without_ignore);
    let expected_size = size_without_ignore - size_with_ignore;
    assert!(
        expected_size >= 100,
        "Expected heap size contribution from Vec<u8> to be at least 100"
    );
}

#[test]
fn refcell() {
    let cell = RefCell::new(42u32);
    assert_eq!(cell.get_heap_size(), 0);
    assert_eq!(cell.get_size(), size_of::<RefCell<u32>>());

    let cell = RefCell::new(String::from("Hello, World!"));
    assert_eq!(cell.get_heap_size(), 13);
    assert_eq!(cell.get_size(), size_of::<RefCell<String>>() + 13);

    let cell = RefCell::new(String::new());
    assert_eq!(cell.get_heap_size(), 0);

    let vec_data = vec![1u32, 2, 3, 4, 5];
    let expected_heap_size = vec_data.capacity() * size_of::<u32>();
    let cell = RefCell::new(vec_data);
    assert_eq!(cell.get_heap_size(), expected_heap_size);
    assert_eq!(
        cell.get_size(),
        size_of::<RefCell<Vec<u32>>>() + expected_heap_size
    );

    let inner = RefCell::new(String::from("nested"));
    let outer = RefCell::new(inner);
    assert_eq!(outer.get_heap_size(), 6);

    let cell = RefCell::new(String::from("borrowed"));
    {
        let _borrowed = cell.borrow();
        assert_eq!(cell.get_heap_size(), 8);
    }
    assert_eq!(cell.get_heap_size(), 8);

    let cell = RefCell::new(String::from("mutable"));
    {
        let _borrowed = cell.borrow_mut();
    }
    assert_eq!(cell.get_heap_size(), 7);

    let boxed = Box::new(vec![1u32, 2, 3]);
    let cell = RefCell::new(boxed);
    let expected_heap_size = size_of::<Vec<u32>>() + 3 * size_of::<u32>();
    assert_eq!(cell.get_heap_size(), expected_heap_size);

    let cell = RefCell::new(String::from("tracker"));
    let (heap_size, _tracker) = cell.get_heap_size_with_tracker(StandardTracker::new());
    assert_eq!(heap_size, 7);
    assert_eq!(heap_size, cell.get_heap_size());

    let cell = RefCell::new(());
    assert_eq!(cell.get_heap_size(), 0);
    assert_eq!(cell.get_size(), size_of::<RefCell<()>>());
}

#[test]
fn covers_heap_size_function() {
    let value = String::from("heap");
    assert_eq!(heap_size(&value), value.get_heap_size());
}

#[test]
fn covers_ranges() {
    let range = String::from("ab")..String::from("cde");
    let range_expected = range.start.get_heap_size() + range.end.get_heap_size();
    assert_eq!(range.get_heap_size(), range_expected);

    let from = (String::from("abcdef"))..;
    assert_eq!(from.get_heap_size(), from.start.get_heap_size());

    let to = ..String::from("xyz");
    assert_eq!(to.get_heap_size(), to.end.get_heap_size());

    let to_inclusive = ..=String::from("xyz");
    assert_eq!(
        to_inclusive.get_heap_size(),
        to_inclusive.end.get_heap_size()
    );

    let full = ..;
    assert_eq!(full.get_heap_size(), 0);

    let inclusive = String::from("left")..=String::from("right");
    let inclusive_expected = inclusive.start().get_heap_size() + inclusive.end().get_heap_size();
    assert_eq!(inclusive.get_heap_size(), inclusive_expected);
}

#[test]
fn covers_collections_remaining_branches() {
    let mut btree_set = BTreeSet::new();
    btree_set.insert(String::from("set"));
    assert!(btree_set.get_heap_size() >= btree_set.iter().map(GetSize::get_size).sum::<usize>());

    let mut linked = LinkedList::new();
    linked.push_back(String::from("linked"));
    assert!(linked.get_heap_size() >= linked.iter().map(GetSize::get_size).sum::<usize>());

    let mut btree_map = BTreeMap::new();
    btree_map.insert(String::from("k"), String::from("value"));
    assert!(btree_map.get_heap_size() >= 6);

    let mut hash_map = HashMap::new();
    hash_map.insert(String::from("k"), String::from("value"));
    assert!(hash_map.get_heap_size() >= size_of::<(String, String)>());

    let mut hash_set = HashSet::new();
    hash_set.insert(String::from("value"));
    assert!(hash_set.get_heap_size() >= size_of::<String>());

    let mut heap = BinaryHeap::new();
    heap.push(String::from("value"));
    assert!(heap.get_heap_size() >= size_of::<String>());

    let mut deque = VecDeque::new();
    deque.push_back(String::from("value"));
    assert!(deque.get_heap_size() >= size_of::<String>());
}

#[test]
fn covers_ownership_remaining_branches() {
    let arc = Arc::new(String::from("arc"));
    let pair = (Arc::clone(&arc), Arc::clone(&arc));
    let (tracked_size, _) = pair.get_heap_size_with_tracker(StandardTracker::new());
    assert_eq!(tracked_size, RC_HEADER + arc.as_ref().get_size());

    let none_value: Option<String> = None;
    assert_eq!(none_value.get_heap_size(), 0);

    let err_value: Result<u32, String> = Err(String::from("err"));
    assert!(err_value.get_heap_size() >= 3);

    let rc = Rc::new(String::from("weak"));
    let weak: RcWeak<String> = Rc::downgrade(&rc);
    assert_eq!(weak.get_heap_size(), 0);

    let arc2 = Arc::new(String::from("weak"));
    let weak2: ArcWeak<String> = Arc::downgrade(&arc2);
    assert_eq!(weak2.get_heap_size(), 0);
}

#[test]
fn covers_std_types_remaining_branches() {
    let c_string = match CString::new("abc") {
        Ok(v) => v,
        Err(err) => panic!("CString::new failed: {err}"),
    };
    assert_eq!(c_string.get_heap_size(), 4);

    // Borrowed forms own nothing, just like `&str`, `&Path` and `&[T]`.
    let c_str: &CStr = c_string.as_c_str();
    assert_eq!(c_str.get_heap_size(), 0);
    assert_eq!(c_str.get_size(), size_of::<&CStr>());

    let os_string = OsString::from("hello");
    assert_eq!(os_string.get_heap_size(), os_string.len());

    let os_str: &OsStr = os_string.as_os_str();
    assert_eq!(os_str.get_heap_size(), 0);
    assert_eq!(os_str.get_size(), size_of::<&OsStr>());

    let path_buf = PathBuf::from("folder/file.txt");
    assert!(path_buf.get_heap_size() >= path_buf.as_os_str().len());

    let path: &Path = path_buf.as_path();
    assert_eq!(path.get_heap_size(), 0);

    let reader = BufReader::with_capacity(32, &b"input"[..]);
    assert!(reader.get_heap_size() >= 32);

    let writer = BufWriter::with_capacity(16, Vec::<u8>::new());
    assert!(writer.get_heap_size() >= 16);
}

#[test]
fn covers_sync_impls() {
    let cell = RefCell::new(String::from("mutably-borrowed"));
    let borrowed = cell.borrow_mut();
    assert_eq!(cell.get_heap_size(), 0);
    drop(borrowed);
    assert!(cell.get_heap_size() >= "mutably-borrowed".len());

    let empty_lock: OnceLock<String> = OnceLock::new();
    assert_eq!(empty_lock.get_heap_size(), 0);
    let full_lock = OnceLock::from(String::from("set"));
    assert!(full_lock.get_heap_size() >= 3);

    let mutex = Mutex::new(String::from("poisoned"));
    std::thread::scope(|scope| {
        let handle = scope.spawn(|| {
            let _guard = match mutex.lock() {
                Ok(guard) => guard,
                Err(err) => err.into_inner(),
            };
            panic!("intentional poison");
        });
        assert!(handle.join().is_err());
    });
    assert!(mutex.get_heap_size() >= 8);

    let rwlock = RwLock::new(String::from("poisoned"));
    std::thread::scope(|scope| {
        let handle = scope.spawn(|| {
            let _guard = match rwlock.write() {
                Ok(guard) => guard,
                Err(err) => err.into_inner(),
            };
            panic!("intentional poison");
        });
        assert!(handle.join().is_err());
    });
    assert!(rwlock.get_heap_size() >= 8);
}

#[test]
fn poisoned_tracker_locks_keep_tracking() {
    /// Poisons a lock by running `lock_and_panic`, which has to panic while holding it.
    fn poison(lock_and_panic: impl FnOnce() + Send) {
        std::thread::scope(|scope| {
            assert!(scope.spawn(lock_and_panic).join().is_err());
        });
    }

    let value = 123_u64;
    let addr = &raw const value;

    let mut mutex = Mutex::new(StandardTracker::new());
    poison(|| {
        let _guard = mutex.lock();
        panic!("intentional poison");
    });
    assert!(mutex.is_poisoned());
    assert!(GetSizeTracker::track(&mut mutex, addr));
    assert!(!GetSizeTracker::track(&mut mutex, addr));

    let mut rwlock = RwLock::new(StandardTracker::new());
    poison(|| {
        let _guard = rwlock.write();
        panic!("intentional poison");
    });
    assert!(rwlock.is_poisoned());
    assert!(GetSizeTracker::track(&mut rwlock, addr));
    assert!(!GetSizeTracker::track(&mut rwlock, addr));

    let mut arc_mutex = Arc::new(Mutex::new(StandardTracker::new()));
    poison(|| {
        let _guard = arc_mutex.lock();
        panic!("intentional poison");
    });
    assert!(arc_mutex.is_poisoned());
    assert!(GetSizeTracker::track(&mut arc_mutex, addr));
    assert!(!GetSizeTracker::track(&mut arc_mutex, addr));

    let mut arc_rwlock = Arc::new(RwLock::new(StandardTracker::new()));
    poison(|| {
        let _guard = arc_rwlock.write();
        panic!("intentional poison");
    });
    assert!(arc_rwlock.is_poisoned());
    assert!(GetSizeTracker::track(&mut arc_rwlock, addr));
    assert!(!GetSizeTracker::track(&mut arc_rwlock, addr));
}

#[test]
// Only newer clippy versions flag the `&mut &mut` below, so the lint cannot be expected.
#[allow(
    clippy::mut_mut,
    reason = "exercises the `&mut T` forwarder impl, which a reborrow would bypass"
)]
#[expect(
    clippy::allow_attributes,
    reason = "the lint only fires on newer clippy versions"
)]
fn covers_tracker_trait_forwarders() {
    let value = 123_u64;
    let addr = &raw const value;

    let mut base = StandardTracker::new();
    let mut by_ref = &mut base;
    assert!(GetSizeTracker::track(&mut by_ref, addr));
    assert!(!GetSizeTracker::track(&mut by_ref, addr));

    let mut boxed = Box::new(StandardTracker::new());
    assert!(GetSizeTracker::track(&mut boxed, addr));
    assert!(!GetSizeTracker::track(&mut boxed, addr));

    let mut locked = Mutex::new(StandardTracker::new());
    assert!(GetSizeTracker::track(&mut locked, addr));
    assert!(!GetSizeTracker::track(&mut locked, addr));

    let mut rw_locked = RwLock::new(StandardTracker::new());
    assert!(GetSizeTracker::track(&mut rw_locked, addr));
    assert!(!GetSizeTracker::track(&mut rw_locked, addr));

    let mut arc_mutex = Arc::new(Mutex::new(StandardTracker::new()));
    assert!(GetSizeTracker::track(&mut arc_mutex, addr));
    assert!(!GetSizeTracker::track(&mut arc_mutex, addr));

    let mut arc_rwlock = Arc::new(RwLock::new(StandardTracker::new()));
    assert!(GetSizeTracker::track(&mut arc_rwlock, addr));
    assert!(!GetSizeTracker::track(&mut arc_rwlock, addr));

    let mut tracker = StandardTracker::new();
    assert!(tracker.track(addr));
    tracker.clear();
    assert!(tracker.track(addr));

    let mut no_tracker = NoTracker::new(false);
    assert!(!no_tracker.answer());
    assert!(!no_tracker.track(addr));
    no_tracker.set_answer(true);
    assert!(no_tracker.answer());
    assert!(no_tracker.track(addr));
}

#[test]
fn references_to_unsized_targets() {
    // References borrow their data, so they never report any heap size, no matter whether the
    // target is sized or not.
    let slice: &[String] = &[String::from("a"), String::from("b")];
    assert_eq!(slice.get_heap_size(), 0);
    assert_eq!(slice.get_size(), size_of::<&[String]>());

    let text: &str = "hello";
    assert_eq!(text.get_heap_size(), 0);
    assert_eq!(text.get_size(), size_of::<&str>());

    let mut owned = String::from("hello");
    let text_mut: &mut str = owned.as_mut_str();
    assert_eq!(text_mut.get_heap_size(), 0);

    let trait_object: &dyn core::fmt::Debug = &42u64;
    assert_eq!(trait_object.get_heap_size(), 0);
    assert_eq!(trait_object.get_size(), size_of::<&dyn core::fmt::Debug>());

    let raw: *const [u8] = &raw const b"raw"[..];
    assert_eq!(raw.get_heap_size(), 0);
}

#[test]
fn derive_fieldless_types_with_generics() {
    // Regression test: the generics were dropped from the generated implementation.
    #[derive(GetSize)]
    struct Marker<const N: usize>;

    #[derive(GetSize)]
    // Only newer clippy versions flag this enum, so the lint cannot be expected.
    #[allow(
        clippy::empty_enums,
        reason = "the derive macro has to support enums without variants"
    )]
    #[expect(
        clippy::allow_attributes,
        reason = "the lint only fires on newer clippy versions"
    )]
    enum Never<const N: usize> {}

    assert_eq!(Marker::<3>.get_heap_size(), 0);
    assert_eq!(Never::<3>::get_stack_size(), 0);
}

#[test]
fn derive_enum_fields_named_like_macro_internals() {
    // Regression test: fields bound by the variant pattern shadowed the locals of the macro.
    #[derive(GetSize)]
    enum Shadowing {
        Named {
            tracker: String,
            total: String,
            total_add: u32,
        },
    }

    let value = Shadowing::Named {
        tracker: String::from("tracker"),
        total: String::from("total"),
        total_add: 1,
    };

    assert_eq!(value.get_heap_size(), "tracker".len() + "total".len());
}

mod size_helpers {
    pub fn twice<T>(value: &Vec<T>) -> usize {
        value.capacity() * size_of::<T>() * 2
    }
}

#[test]
fn derive_size_fn_accepts_paths() {
    // Regression test: `size_fn` only accepted a bare identifier.
    #[derive(GetSize)]
    struct Struct {
        #[get_size(size_fn = size_helpers::twice)]
        value: Vec<u8>,
    }

    #[derive(GetSize)]
    enum Enum {
        Tuple(#[get_size(size_fn = size_helpers::twice::<u8>)] Vec<u8>),
    }

    assert_eq!(
        Struct {
            value: Vec::with_capacity(8)
        }
        .get_heap_size(),
        16
    );
    assert_eq!(Enum::Tuple(Vec::with_capacity(8)).get_heap_size(), 16);
}

#[test]
fn shared_ownership_is_deduplicated_without_derive() {
    // Regression test: only derived types tracked shared ownership by default, so the same data
    // reported a different size depending on whether a derived type wrapped it.
    #[derive(GetSize)]
    struct Wrapper(Vec<Arc<Vec<u8>>>);

    let shared = Arc::new(vec![0u8; 1000]);
    let handles = vec![Arc::clone(&shared), Arc::clone(&shared), shared];

    let once = handles.capacity() * size_of::<Arc<Vec<u8>>>()
        + RC_HEADER
        + size_of::<Vec<u8>>()
        + handles[0].capacity();

    assert_eq!(handles.get_heap_size(), once);
    assert_eq!(Wrapper(handles.clone()).get_heap_size(), once);

    // Every handle can still be counted on request.
    let (untracked, _) = handles.get_heap_size_with_tracker(NoTracker::new(true));
    assert!(untracked > once);
}

#[test]
fn shared_allocations_include_their_counters() {
    assert_eq!(Rc::new(1u64).get_heap_size(), RC_HEADER + size_of::<u64>());
    assert_eq!(Arc::new(1u64).get_heap_size(), RC_HEADER + size_of::<u64>());

    // The value is padded up to the alignment of the counters.
    assert_eq!(
        Rc::new(1u8).get_heap_size(),
        RC_HEADER + align_of::<usize>()
    );
}

#[test]
fn linked_list_includes_its_links() {
    let list: LinkedList<u64> = (0..10).collect();
    assert_eq!(
        list.get_heap_size(),
        10 * (2 * size_of::<usize>() + size_of::<u64>())
    );
}

#[test]
fn os_string_reports_capacity() {
    // Regression test: the length was reported instead of the allocated capacity.
    let value = OsString::with_capacity(100);
    assert_eq!(value.get_heap_size(), value.capacity());
    assert!(value.get_heap_size() >= 100);
}

#[test]
fn cells() {
    use std::cell::{Cell, OnceCell};

    let cell = Cell::new(5u64);
    assert_eq!(cell.get_heap_size(), 0);
    assert_eq!(cell.get_size(), size_of::<u64>());

    let empty: OnceCell<String> = OnceCell::new();
    assert_eq!(empty.get_heap_size(), 0);

    let filled = OnceCell::from(String::from("filled"));
    assert_eq!(filled.get_heap_size(), "filled".len());
}

#[test]
fn transparent_wrappers() {
    use std::cmp::Reverse;
    use std::mem::ManuallyDrop;
    use std::num::{Saturating, Wrapping};
    use std::ops::Bound;

    assert_eq!(Wrapping(5u8).get_heap_size(), 0);
    assert_eq!(Wrapping(5u8).get_size(), size_of::<u8>());
    assert_eq!(Saturating(5u32).get_heap_size(), 0);
    assert_eq!(Reverse(String::from("reverse")).get_heap_size(), 7);

    let manual = ManuallyDrop::new(String::from("manual"));
    assert_eq!(manual.get_heap_size(), 6);
    drop(ManuallyDrop::into_inner(manual));

    assert_eq!(Bound::Included(String::from("in")).get_heap_size(), 2);
    assert_eq!(Bound::Excluded(String::from("out")).get_heap_size(), 3);
    assert_eq!(Bound::<String>::Unbounded.get_heap_size(), 0);
}

#[test]
fn pointers_own_nothing() {
    use std::ptr::NonNull;
    use std::sync::atomic::AtomicPtr;

    let mut value = String::from("pointed at");

    let non_null = NonNull::from(&mut value);
    assert_eq!(non_null.get_heap_size(), 0);
    assert_eq!(non_null.get_size(), size_of::<usize>());

    // Unsized targets work as well.
    let slice: NonNull<str> = NonNull::from(value.as_str());
    assert_eq!(slice.get_heap_size(), 0);

    let atomic = AtomicPtr::new(&raw mut value);
    assert_eq!(atomic.get_heap_size(), 0);
}

#[test]
fn pinned_pointers() {
    use std::pin::Pin;

    let value = String::from("pinned");

    assert_eq!(GetSize::get_heap_size(&Pin::new(&value)), 0);
    let mut target = String::from("pinned");
    assert_eq!(GetSize::get_heap_size(&Pin::new(&mut target)), 0);

    // A pinned owning pointer reports the same as the pointer itself.
    let boxed = Box::new(value.clone());
    assert_eq!(
        Box::pin(value.clone()).get_heap_size(),
        boxed.get_heap_size()
    );

    let rc = Rc::new(value.clone());
    assert_eq!(Rc::pin(value.clone()).get_heap_size(), rc.get_heap_size());

    let arc = Arc::new(value.clone());
    assert_eq!(Arc::pin(value).get_heap_size(), arc.get_heap_size());

    // Pinned and unpinned handles to one allocation are only counted once.
    let pinned = Pin::new(Rc::clone(&rc));
    assert_eq!((Rc::clone(&rc), pinned).get_heap_size(), rc.get_heap_size());

    let pinned = Pin::new(Arc::clone(&arc));
    assert_eq!(
        (Arc::clone(&arc), pinned).get_heap_size(),
        arc.get_heap_size()
    );
}

#[test]
fn network_addresses() {
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};

    let v4 = Ipv4Addr::LOCALHOST;
    let v6 = Ipv6Addr::LOCALHOST;

    assert_eq!(v4.get_heap_size(), 0);
    assert_eq!(v6.get_heap_size(), 0);
    assert_eq!(IpAddr::V4(v4).get_heap_size(), 0);
    assert_eq!(SocketAddrV4::new(v4, 80).get_heap_size(), 0);
    assert_eq!(SocketAddrV6::new(v6, 80, 0, 0).get_heap_size(), 0);

    let socket = SocketAddr::new(IpAddr::V6(v6), 80);
    assert_eq!(socket.get_heap_size(), 0);
    assert_eq!(socket.get_size(), size_of::<SocketAddr>());
}

#[test]
fn boxed_unsized_strings() {
    let path: Box<Path> = PathBuf::from("some/path").into_boxed_path();
    assert_eq!(path.get_heap_size(), "some/path".len());

    let os_str: Box<OsStr> = OsString::from("os string").into_boxed_os_str();
    assert_eq!(os_str.get_heap_size(), "os string".len());

    let c_str: Box<CStr> = CString::new("c string").unwrap().into_boxed_c_str();
    // The terminating nul byte is part of the allocation.
    assert_eq!(c_str.get_heap_size(), "c string".len() + 1);
}

#[test]
fn weak_handles_to_unsized_targets() {
    let rc: Rc<str> = Rc::from("unsized");
    let weak: RcWeak<str> = Rc::downgrade(&rc);
    assert_eq!(weak.get_heap_size(), 0);

    let arc: Arc<[u8]> = Arc::from([1u8, 2, 3]);
    let weak: ArcWeak<[u8]> = Arc::downgrade(&arc);
    assert_eq!(weak.get_heap_size(), 0);
}

#[test]
fn tracker_accepts_unsized_targets() {
    let text: Rc<str> = Rc::from("unsized");
    let slice: Rc<[u8]> = Rc::from([1u8, 2, 3]);

    let mut tracker = StandardTracker::new();
    assert!(tracker.track(Rc::as_ptr(&text)));
    assert!(!tracker.track(Rc::as_ptr(&text)));
    assert!(tracker.track(Rc::as_ptr(&slice)));

    // Only the address identifies the object, not the length carried by the pointer.
    let prefix: *const [u8] = &raw const slice[..1];
    assert!(!tracker.track(prefix));
}

#[test]
fn hash_collections_need_no_hasher_bounds() {
    // Regression test: the hasher had to implement `BuildHasher` although it is never used.
    struct NotAHasher;

    let map: HashMap<u64, String, NotAHasher> = HashMap::with_hasher(NotAHasher);
    assert_eq!(map.get_heap_size(), 0);

    let set: HashSet<u64, NotAHasher> = HashSet::with_hasher(NotAHasher);
    assert_eq!(set.get_heap_size(), 0);
}

#[test]
fn phantom_data_of_unsized_targets() {
    // A typed identifier, which does not own what it is typed after.
    #[derive(GetSize)]
    #[get_size(ignore(T))]
    struct Id<T: ?Sized> {
        raw: u64,
        marker: core::marker::PhantomData<T>,
    }

    let id = Id::<dyn core::fmt::Debug> {
        raw: 1,
        marker: core::marker::PhantomData,
    };
    assert_eq!(id.get_heap_size(), 0);
    assert_eq!(core::marker::PhantomData::<str>.get_size(), 0);
}

#[test]
fn shared_unsized_strings() {
    let c_str: &CStr = c"hello";
    let os_str = OsStr::new("hello");
    let path = Path::new("hello");
    // Five bytes after the counters, plus the nul terminator of the C string.
    let padded = rc_bytes_size(5);
    let padded_c = rc_bytes_size(6);

    assert_eq!(Rc::<CStr>::from(c_str).get_heap_size(), padded_c);
    assert_eq!(Arc::<CStr>::from(c_str).get_heap_size(), padded_c);
    assert_eq!(Rc::<OsStr>::from(os_str).get_heap_size(), padded);
    assert_eq!(Arc::<OsStr>::from(os_str).get_heap_size(), padded);
    assert_eq!(Rc::<Path>::from(path).get_heap_size(), padded);
    assert_eq!(Arc::<Path>::from(path).get_heap_size(), padded);

    // Several handles to one allocation are counted once.
    let shared = Arc::<Path>::from(path);
    assert_eq!((Arc::clone(&shared), shared).get_heap_size(), padded);
}

#[test]
fn derive_packed_struct() {
    #[derive(GetSize)]
    #[repr(C, packed)]
    struct Packed {
        flag: u8,
        value: u64,
        #[get_size(size_fn = twice)]
        helped: u32,
        #[get_size(ignore)]
        name: String,
    }

    fn twice(value: &u32) -> usize {
        // The helper gets a reference to an aligned copy of the field.
        assert!(core::ptr::from_ref(value).is_aligned());
        2 * size_of::<u32>()
    }

    let packed = Packed {
        flag: 1,
        value: 2,
        helped: 3,
        name: String::from("ignored"),
    };
    assert_eq!(packed.get_heap_size(), 2 * size_of::<u32>());
}

#[test]
fn standard_tracker_is_const_and_clone() {
    const TRACKER: StandardTracker = StandardTracker::new();

    let value = 1_u64;
    let addr = &raw const value;

    let mut tracker = TRACKER;
    assert!(tracker.track(addr));

    // A clone remembers what the original has seen, but is independent from then on.
    let mut clone = tracker.clone();
    assert!(!clone.track(addr));
    let other = 2_u64;
    assert!(clone.track(&raw const other));
    assert!(tracker.track(&raw const other));
}

#[test]
fn no_tracker_default_answers_false() {
    let shared = Rc::new(String::from("shared"));

    assert!(!NoTracker::default().answer());
    assert_eq!(shared.get_heap_size_with_tracker(NoTracker::default()).0, 0);
    assert_eq!(
        shared.get_heap_size_with_tracker(NoTracker::new(true)).0,
        shared.get_heap_size()
    );
}
