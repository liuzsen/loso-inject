// Copyright (c) 2025
//
// SPDX-License-Identifier: MIT

use loso_inject::{Inject, TypeFactory};
use loso_inject_macros::{inject, inject_singleton};

fn main() {
    let factory = TypeFactory::new();
    let _a: AA<BB, u8> = factory.produce();
    let c: CC = TypeFactory::new().produce();
    assert_eq!(c.a, u8::default());

    let d: DD = TypeFactory::new().add_instance(2_u8).produce();
    assert_eq!(d.a, 2);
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

struct CC {
    a: u8,
}

#[inject]
impl CC {
    fn new(#[default] a: u8) -> Self {
        Self { a }
    }
}

#[derive(Clone)]
struct DD {
    a: u8,
}

#[inject_singleton]
impl DD {
    fn new(#[instance_clone] a: u8) -> Self {
        Self { a }
    }
}

