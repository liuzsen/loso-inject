// Copyright (c) 2025
//
// SPDX-License-Identifier: MIT

use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

use frunk::{
    HCons, HNil,
    hlist::{HList, Plucker, Selector},
};

pub use loso_inject_macros::Inject;
pub use loso_inject_macros::InjectSingleton;

pub trait Inject<Context, Index>: Sized {
    type OutContext;

    fn inject(context: Context) -> (Self, Self::OutContext);
}

pub trait SingletonContainer {
    fn get_singleton<T: 'static>(&self) -> Option<&T>;
    fn add_singleton<T: 'static>(&mut self, t: T);
}

pub struct TypeFactory<H> {
    hlist: H,
    singletons: HashMap<TypeId, Box<dyn Any>>,
}

impl<T, I, H> Plucker<T, I> for TypeFactory<H>
where
    H: Plucker<T, I>,
{
    type Remainder = TypeFactory<<H as Plucker<T, I>>::Remainder>;

    fn pluck(self) -> (T, Self::Remainder) {
        let (t, remain) = self.hlist.pluck();
        (
            t,
            TypeFactory {
                hlist: remain,
                singletons: self.singletons,
            },
        )
    }
}

impl<T, I, H> Selector<T, I> for TypeFactory<H>
where
    H: Selector<T, I>,
{
    fn get(&self) -> &T {
        self.hlist.get()
    }

    fn get_mut(&mut self) -> &mut T {
        self.hlist.get_mut()
    }
}

impl<H> TypeFactory<H> {
    pub fn produce<T, I>(self) -> T
    where
        T: Inject<Self, I>,
    {
        let (t, _) = T::inject(self);
        t
    }
}

impl TypeFactory<HNil> {
    pub fn new() -> Self {
        Self {
            hlist: HNil,
            singletons: HashMap::new(),
        }
    }
}

impl<H> TypeFactory<H>
where
    H: HList,
{
    pub fn add_instance<T>(self, instance: T) -> TypeFactory<HCons<T, H>> {
        TypeFactory {
            hlist: self.hlist.prepend(instance),
            singletons: self.singletons,
        }
    }
}

impl<H> SingletonContainer for TypeFactory<H> {
    fn get_singleton<T: 'static>(&self) -> Option<&T> {
        self.singletons
            .get(&TypeId::of::<T>())
            .map(|t| t.downcast_ref().unwrap())
    }

    fn add_singleton<T: 'static>(&mut self, t: T) {
        let _ = self.singletons.insert(t.type_id(), Box::new(t));
    }
}
