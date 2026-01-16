use frunk::{HCons, hlist::Selector};

mod container;
mod provider;
mod provider2;
mod provider3;
mod provider4;

pub trait Injectable<C, SelfIndex, DepIndex> {
    fn build(context: &mut C) -> Self;
}

struct A {
    num: u32,
    b: B,
}

struct B {}

impl<C, Index, DepIndex> Injectable<C, Index, DepIndex> for A
where
    C: HasInstance<u32, Index>,
{
    fn build(context: &mut C) -> Self {
        todo!()
    }
}

pub trait HasInstance<T, Index> {
    fn get(&self) -> &T;
}

pub struct ProviderContext<I> {
    instances: I,
}

fn aa() {
    use frunk::prelude::*;
    use frunk::{self, Generic, LabelledGeneric, Semigroup, hlist, hlist_pat, monoid};

    // Combining Monoids
    let v = vec![Some(1), Some(3)];
    assert_eq!(monoid::combine_all(&v), Some(4));

    // HLists
    let h = hlist![1, "hi"];
    assert_eq!(h.len(), 2);
    let hlist_pat!(a, b) = h;
    assert_eq!(a, 1);
    assert_eq!(b, "hi");

    let h1 = hlist![Some(1), 3.3, 53i64, "hello".to_owned()];
    let h2 = hlist![Some(2), 1.2, 1i64, " world".to_owned()];
    let h3 = hlist![Some(3), 4.5, 54, "hello world".to_owned()];

    // let (a, b): (i64, _) = h3.pluck();

    let (reshaped, remainder): (frunk::HList![f32, i32, String], _) = h3.sculpt();

    // assert_eq!(h1.combine(&h2), h3);
}

mod bbb {
    use teloc::*;

    // Declare your structs
    struct ConstService {
        number: i32,
    }
    // #[inject] macro is indicate that dependency can be constructed using this function
    #[inject]
    impl ConstService {
        pub fn new(number: &i32) -> Self {
            ConstService { number: *number }
        }
    }

    // Derive macro can be used when all fields implement `Dependency` trait, but
    // we recommend using the #[inject] macro it in production code instead.
    #[derive(Dependency)]
    struct Controller {
        number_service: ConstService,
    }

    fn main() {
        // Create `ServiceProvider` struct that store itself all dependencies
        let sp = ServiceProvider::new()
            // Add dependency with `Singleton` lifetime. More about lifetimes see above.
            .add_singleton::<ConstService>()
            // Add dependency with `Transient` lifetime. More about lifetimes see above.
            .add_transient::<Controller>();

        // let controller: &ConstService = sp.resolve();

        // // Fork `ServiceProvider`. It creates a new `ServiceProvider` which will have
        // // access to the dependencies from parent `ServiceProvider`.
        let scope = sp
            // .fork() method creates a local mutable scope with self parent immutable `ServiceProvider`.
            .fork()
            // Add an instance of `i32` that will be used when `ConstService` will be initialized.
            .add_instance(10_i32);
        // Get dependency from `ServiceProvider`
        let controller: &ConstService = scope.resolve();
        // assert_eq!(controller.number_service.number, 10);
    }
}

mod ccc {
    use std::marker::PhantomData;

    pub struct Here {
        _priv: (),
    }

    /// Used as an index into an `HList`.
    ///
    /// `There<T>` is 1 + `T`.
    ///
    /// Users should normally allow type inference to create this type.
    pub struct There<T> {
        _marker: PhantomData<T>,
    }

    impl<T, Tail> Selector<T, Here> for HCons<T, Tail> {
        fn get2(&self) -> &T {
            &self.head
        }

        fn get_mut(&mut self) -> &mut T {
            &mut self.head
        }
    }

    impl<Head, Tail, FromTail, TailIndex> Selector<FromTail, There<TailIndex>> for HCons<Head, Tail>
    where
        Tail: Selector<FromTail, TailIndex>,
    {
        fn get2(&self) -> &FromTail {
            self.tail.get2()
        }

        fn get_mut(&mut self) -> &mut FromTail {
            self.tail.get_mut()
        }
    }

    pub trait Selector<S, I> {
        /// Borrow an element by type from an HList.
        ///
        /// Please see the [inherent method] for more information.
        ///
        /// The only difference between that inherent method and this
        /// trait method is the location of the type parameters
        /// (here, they are on the trait rather than the method).
        ///
        /// [inherent method]: struct.HCons.html#method.get
        fn get2(&self) -> &S;

        /// Mutably borrow an element by type from an HList.
        ///
        /// Please see the [inherent method] for more information.
        ///
        /// The only difference between that inherent method and this
        /// trait method is the location of the type parameters
        /// (here, they are on the trait rather than the method).
        ///
        /// [inherent method]: struct.HCons.html#method.get_mut
        fn get_mut(&mut self) -> &mut S;
    }

    use frunk::{HCons, HNil};

    fn aa(h: HCons<String, HCons<u32, HNil>>) {
        let a: &String = h.get2();
        let b: &u32 = h.get2();
        todo!()
    }
}
