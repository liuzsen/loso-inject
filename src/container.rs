use std::marker::PhantomData;

use frunk::{
    HNil,
    hlist::{Plucker, Sculptor},
};

use crate::provider::{ResolveContainer, Resolver};

pub trait Container {
    type Data;
    fn init(data: Self::Data) -> Self;
}

#[derive(Debug)]
pub struct TransientContainer<T>(PhantomData<T>);

impl<T> Container for TransientContainer<T> {
    type Data = ();

    fn init(_: ()) -> Self {
        Self(PhantomData)
    }
}

#[derive(Debug)]
pub struct InstanceContainer<T>(T);

impl<T, Index> Plucker<T, Index> for InstanceContainer<T> {
    type Remainder = HNil;

    fn pluck(self) -> (T, Self::Remainder) {
        (self.0, HNil)
    }
}

impl<T> Container for InstanceContainer<T> {
    type Data = T;

    fn init(instance: T) -> Self {
        Self(instance)
    }
}

impl<T, SP, Index> Resolver<InstanceContainer<T>, T, Index> for SP
where
    SP: Sculptor<InstanceContainer<T>, Index>,
    InstanceContainer<T>: ResolveContainer<T, HNil>,
{
    type Remainder = SP::Remainder;

    fn resolve(self) -> (T, Self::Remainder) {
        let (this, remain) = self.sculpt();
        (InstanceContainer::resolve_container(this, || HNil), remain)
    }
}

impl<T> ResolveContainer<T, HNil> for InstanceContainer<T> {
    fn resolve_container<F: Fn() -> HNil>(ct: Self, _: F) -> T {
        ct.0
    }
}

impl<T, SP, Index> Resolver<TransientContainer<T>, T, Index> for SP
where
    SP: Sculptor<InstanceContainer<T>, Index>,
    InstanceContainer<T>: ResolveContainer<T, HNil>,
{
    type Remainder = SP::Remainder;

    fn resolve(self) -> (T, Self::Remainder) {
        todo!()
    }
}

// impl<'a, T, SP, Index, Deps, Infer> Resolver<TransientContainer<T>, T, (Index, Deps, Infer)> for SP
// where
//     SP: Plucker<TransientContainer<T>, Index> + GetDependencies<'a, Deps, Infer>,
//     T: Dependency<Deps> + 'a,
//     TransientContainer<T>: ResolveContainer<'a, T, Deps>,
// {
//     fn resolve(&'a self) -> T {
//         TransientContainer::resolve_container(self.get(), || self.get_deps())
//     }
// }

pub trait GetDependencies<'a, Deps, Indexes> {
    fn get_deps(&'a self) -> Deps;
}

mod impls {
    use crate::provider::Resolver;

    use super::GetDependencies;
    use frunk::hlist::HList;
    use frunk::{HCons, HNil};

    impl<'a, T, TRest, Cont, Infer, InferRest, SP>
        GetDependencies<'a, HCons<T, TRest>, HCons<(Cont, Infer), InferRest>> for SP
    where
        TRest: HList,
        SP: Resolver<Cont, T, Infer> + GetDependencies<'a, TRest, InferRest>,
    {
        fn get_deps(&'a self) -> HCons<T, TRest> {
            todo!()
            // GetDependencies::<TRest, InferRest>::get_deps(self).prepend(self.resolve())
        }
    }
    impl<'a, S> GetDependencies<'a, HNil, HNil> for S {
        fn get_deps(&'a self) -> HNil {
            HNil
        }
    }
}
