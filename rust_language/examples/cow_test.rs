use std::borrow::Cow;
use std::ops::Deref;

struct TestData<'a> {
    info: Cow<'a, &'a str>,
}

const WORLD: &'static str = "world";

fn main() {
    let a = TestData {
        info: Cow::Borrowed(&"hello"),
    };
    assert_eq!(a.info.deref(), &"hello");

    let a = TestData {
        info: Cow::Borrowed(&WORLD),
    };
    assert_eq!(*a.info, WORLD);
}
