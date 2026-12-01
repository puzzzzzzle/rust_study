const HELLO: &'static str = "hello world";

struct Branch<const B: bool>;
trait Select {
    type OutType;
    fn make() -> Self::OutType;
}

impl Select for Branch<true> {
    type OutType = i64;
    fn make() -> Self::OutType {
        42 as Self::OutType
    }
}

impl Select for Branch<false> {
    type OutType = &'static str;
    fn make() -> Self::OutType {
        HELLO
    }
}
fn make<const B: bool>() -> <Branch<B> as Select>::OutType
where
    Branch<B>: Select,
{
    <Branch<B> as Select>::make()
}

fn main() {
    let a = make::<true>();
    assert_eq!(a, 42);
    let a = make::<false>();
    assert_eq!(a, HELLO);
}
