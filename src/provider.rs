use frunk::{
    HCons, HNil,
    hlist::{HList, Plucker},
};

use crate::container::{Container, InstanceContainer, TransientContainer};

#[derive(Debug)]
pub struct ServiceProvider<Parent, Conts> {
    parent: Parent,
    containers: Conts,
}

#[derive(Debug)]
pub struct EmptyServiceProvider;

impl ServiceProvider<EmptyServiceProvider, HNil> {
    /// Create an empty instance of `ServiceProvider`
    pub fn new() -> Self {
        ServiceProvider {
            parent: EmptyServiceProvider,
            containers: HNil,
        }
    }
}

impl Default for ServiceProvider<EmptyServiceProvider, HNil> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Parent, Conts> ServiceProvider<Parent, Conts> {
    pub(crate) fn dependencies(&self) -> &Conts {
        &self.containers
    }
}

impl<Parent, Conts: HList> ServiceProvider<Parent, Conts> {
    pub fn _add<Cont: Container>(
        self,
        data: Cont::Data,
    ) -> ServiceProvider<Parent, HCons<Cont, Conts>> {
        let ServiceProvider { parent, containers } = self;
        ServiceProvider {
            parent,
            containers: containers.prepend(Container::init(data)),
        }
    }

    pub fn add_transient<T>(self) -> ServiceProvider<Parent, HCons<TransientContainer<T>, Conts>>
    where
        TransientContainer<T>: Container<Data = ()>,
    {
        self._add::<TransientContainer<T>>(())
    }

    pub fn add_instance<T>(
        self,
        data: T,
    ) -> ServiceProvider<Parent, HCons<InstanceContainer<T>, Conts>>
    where
        InstanceContainer<T>: Container<Data = T>,
    {
        self._add::<InstanceContainer<T>>(data)
    }
}

pub struct SelfIndex<InnerIndex>(InnerIndex);
pub struct ParentIndex<InnerIndex>(InnerIndex);

impl<Parent, Conts, T, Index> Plucker<T, SelfIndex<Index>> for ServiceProvider<Parent, Conts>
where
    Conts: Plucker<T, Index>,
{
    type Remainder = Conts::Remainder;

    fn pluck(self) -> (T, Self::Remainder) {
        self.containers.pluck()
    }
}

impl<Parent, Conts, T, Index> Plucker<T, ParentIndex<Index>> for ServiceProvider<Parent, Conts>
where
    Parent: Plucker<T, Index>,
{
    type Remainder = Parent::Remainder;

    fn pluck(self) -> (T, Self::Remainder) {
        self.parent.pluck()
    }
}

pub trait Resolver<Cont, T, Infer> {
    type Remainder;

    fn resolve(self) -> (T, Self::Remainder);
}

pub trait ResolveContainer<T, Deps> {
    fn resolve_container<F: Fn() -> Deps>(ct: Self, deps: F) -> T;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Controller {
        number_service: ConstService,
    }

    struct ConstService {
        number: i32,
    }

    #[test]
    fn feature() {
        let sp = ServiceProvider::new()
            .add_transient::<Controller>()
            .add_instance(ConstService { number: 1 })
            .add_instance(10_i32);

        // let a: ConstService = Resolver::resolve(sp);
    }
}
