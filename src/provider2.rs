use std::{cell::OnceCell, marker::PhantomData};

use frunk::{
    HCons, HNil,
    hlist::{HList, Plucker, Sculptor, Selector},
};

pub trait Resolver<T, Infer, Conts> {
    fn resolve(self) -> T;
}

pub trait GetDependencies<Deps, Indexes> {
    type Remainder;

    fn get_deps(self) -> (Deps, Self::Remainder);
}

pub struct ServiceProvider<Parent, Conts> {
    parent: Parent,
    containers: Conts,
}

pub struct TransientContainer<T>(PhantomData<T>);

impl<T> TransientContainer<T> {
    fn new() -> Self {
        TransientContainer(PhantomData)
    }
}

pub trait Dependency {
    type Deps;

    fn init(deps: Self::Deps) -> Self;
}

struct Transient;

impl<T, Index, Parent, Conts> Resolver<T, Index, Transient> for ServiceProvider<Parent, Conts>
where
    T: Dependency,
    Self: GetDependencies<T::Deps, Index>,
{
    fn resolve(self) -> T {
        let (deps, remain) = self.get_deps();

        T::init(deps)
    }
}

struct Instance<T>(T);

impl<T, Index, Parent, Conts> Resolver<T, Index, Instance<T>> for ServiceProvider<Parent, Conts>
where
    Conts: Plucker<Instance<T>, Index>,
{
    fn resolve(self) -> T {
        let (t, _) = self.containers.pluck();
        t.0
    }
}

struct Singleton<T>(OnceCell<T>);

impl<T, Index, Parent, Conts> Resolver<T, Index, Singleton<T>> for ServiceProvider<Parent, Conts>
where
    Self: Resolver<T, Index, Transient>,
    Conts: Selector<Singleton<T>, Index>,
    T: Clone,
{
    fn resolve(self) -> T {
        let s = self.containers.get();
        match s.0.get() {
            Some(t) => return t.clone(),
            None => {
                todo!()
                // let t = self.resolve();
                // s.0.get_or_init(|| t).clone()
                // s.0.get_or_init(move || self.resolve())
            }
        }
    }
}

impl<T, TRest, Infer, InferRest, Parent, Conts> GetDependencies<HCons<T, TRest>, (Infer, InferRest)>
    for ServiceProvider<Parent, Conts>
where
    Self: GetDependencies<TRest, InferRest>,
    <Self as GetDependencies<TRest, InferRest>>::Remainder: Resolver<T, Infer, Transient>,
    TRest: HList,
{
    type Remainder = ();

    fn get_deps(self) -> (HCons<T, TRest>, Self::Remainder) {
        let (rest, remain) = self.get_deps();
        let t = remain.resolve();
        (rest.prepend(t), ())
    }
}

impl<Parent, Conts> GetDependencies<HNil, HNil> for ServiceProvider<Parent, Conts> {
    type Remainder = Self;

    fn get_deps(self) -> (HNil, Self::Remainder) {
        (HNil, self)
    }
}

mod ttt {
    use frunk::HList;

    use super::*;

    struct AA {}

    struct BB {}

    impl Dependency for BB {
        type Deps = HNil;

        fn init(deps: Self::Deps) -> Self {
            todo!()
        }
    }

    type Dep = HList!(BB);

    impl Dependency for AA {
        type Deps = Dep;

        fn init(deps: Self::Deps) -> Self {
            todo!()
        }
    }

    fn feature() {
        let sp = ServiceProvider {
            parent: 1,
            containers: 2,
        };
        let a: AA = sp.resolve();
    }
}
