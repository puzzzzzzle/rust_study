#![allow(dead_code)]

use std::mem::needs_drop;
use std::ops::Drop;

macro_rules! assert_no_drop {
    ($type:ty) => {
        const _: () = assert!(
            !::std::mem::needs_drop::<$type>(),
            concat!(stringify!($type), " must not require drop glue")
        );
    };
}

macro_rules! assert_pod {
    ($type:ty) => {
        const _: () = {
            fn check<T: ::bytemuck::Pod>() {}
            let _ = check::<$type>;
        };
    };
}

// 不能derive copy, 有析构函数
#[derive(Default, Debug, Clone)]
struct NeedsDrop {
    id: i32,
}
impl Drop for NeedsDrop {
    fn drop(&mut self) {
        println!("NeedsDrop({}) droped!", self.id)
    }
}

// 同理, 不能包含有drop的子对象
#[derive(Debug, Default, Clone)]
struct HasNeedsDrop {
    a: NeedsDrop,
}
// 无法通过检查
// assert_no_drop!(HasNeedsDrop);

#[derive(Debug, Default, Clone)]
struct TrivalCopyable<'a> {
    a: i32,
    // b: String,
    // c:NeedsDrop,
    d: &'a str,
}
assert_no_drop!(TrivalCopyable);
// assert_pod!(TrivalCopyable);

// No destructor does not imply that copying is safe or that the layout is C-compatible.
struct NoDropButNotCopy {
    id: i32,
}
assert_no_drop!(NoDropButNotCopy);
assert_no_drop!(&mut i32);
assert_no_drop!(std::mem::ManuallyDrop<String>);

// C: struct FfiRecord { uint32_t id; uint32_t flags; float value; };
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, bytemuck::Zeroable, bytemuck::Pod)]
struct FfiRecord {
    id: u32,
    flags: u32,
    value: f32,
}
assert_pod!(FfiRecord);

// Valid C-style layout with Copy, but Pod rejects its implicit padding.
// Adding bytemuck::Zeroable and bytemuck::Pod to the derives fails.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct PaddedCRecord {
    tag: u8,
    value: u32,
}

struct WrapperStruct<T>{
    a:T,
}
assert_no_drop!(WrapperStruct<i32>);

fn main() {
    {
        let _a = NeedsDrop::default();
        let _a = HasNeedsDrop::default();
        assert!(needs_drop::<NeedsDrop>());
        assert!(needs_drop::<HasNeedsDrop>());
    }

    let record = FfiRecord {
        id: 7,
        flags: 1,
        value: 2.5,
    };
    let bytes = bytemuck::bytes_of(&record);
    let copied = bytemuck::pod_read_unaligned::<FfiRecord>(bytes);
    assert_eq!(record, copied);
    println!("FfiRecord copied through {} bytes: {copied:?}", bytes.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn no_drop_is_weaker_than_pod() {
        assert!(!needs_drop::<NoDropButNotCopy>());
        assert!(!needs_drop::<&mut i32>());
        assert!(!needs_drop::<std::mem::ManuallyDrop<String>>());
        assert!(needs_drop::<TrivalCopyable>());
        assert!(needs_drop::<HasNeedsDrop>());
    }

    #[test]
    fn pod_has_c_field_order_and_no_padding() {
        assert_eq!(offset_of!(FfiRecord, id), 0);
        assert_eq!(offset_of!(FfiRecord, flags), size_of::<u32>());
        assert_eq!(offset_of!(FfiRecord, value), 2 * size_of::<u32>());
        assert_eq!(
            size_of::<FfiRecord>(),
            2 * size_of::<u32>() + size_of::<f32>()
        );
        assert!(!needs_drop::<FfiRecord>());
    }

    #[test]
    fn pod_bytes_round_trip() {
        let record = FfiRecord {
            id: 7,
            flags: 1,
            value: 2.5,
        };
        let copied_bytes = bytemuck::bytes_of(&record).to_vec();
        let copied = bytemuck::pod_read_unaligned::<FfiRecord>(&copied_bytes);
        assert_eq!(record, copied);
    }
}
