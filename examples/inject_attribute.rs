use lolibaso_inject::{Inject, TypeFactory};
use loso_inject_macros::inject;

fn main() {
    let factory = TypeFactory::new();
    let _a: AA<BB, u8> = factory.produce();
}

struct AA<B, D> {
    _b: B,
    phantom: std::marker::PhantomData<D>,
}

#[derive(Inject)]
struct BB;

#[inject]
impl<B, D> AA<B, D> {
    fn new(b: B) -> Self {
        println!("new AA");
        Self {
            _b: b,
            phantom: std::marker::PhantomData,
        }
    }
}
