use std::sync::{Arc, Mutex};

use frunk::{hlist::Plucker, indices::Here};
use lolibaso_inject::{Inject, SingletonContainer, TypeFactory};

pub struct AA<B, D, E> {
    pub b: B,
    pub c: CC,
    phantom: std::marker::PhantomData<D>,
    pub e: E,
}

impl<B, D, E> AA<B, D, E> {
    pub fn new(b: B, c: CC, e: E) -> Self {
        AA {
            b,
            c,
            phantom: std::marker::PhantomData::<D>::default(),
            e,
        }
    }
}

pub struct BB {}

pub struct CC {}

pub struct DD {}

impl<Context> Inject<Context, frunk::indices::Here> for BB {
    type OutContext = Context;

    fn inject(context: Context) -> (Self, Self::OutContext) {
        (BB {}, context)
    }
}

impl<Context> Inject<Context, frunk::indices::Here> for CC {
    type OutContext = Context;

    fn inject(context: Context) -> (Self, Self::OutContext) {
        (CC {}, context)
    }
}

impl<Context> Inject<Context, frunk::indices::Here> for DD {
    type OutContext = Context;

    fn inject(context: Context) -> (Self, Self::OutContext) {
        (DD {}, context)
    }
}

#[derive(Clone)]
pub struct EE {
    pub singleton: Arc<Mutex<Option<String>>>,
}

impl EE {
    pub fn new() -> Self {
        EE {
            singleton: Arc::new(Mutex::new(None)),
        }
    }
}

// todo: 使用宏生成代码
//
// #[inject_singleton]
// impl FF {
//     pub fn new() -> Self {
//         EE {
//             singleton: Arc::new(Mutex::new(None)),
//         }
//     }
// }
impl<Context> Inject<Context, Here> for EE
where
    Context: SingletonContainer,
{
    type OutContext = Context;

    fn inject(mut context: Context) -> (Self, Self::OutContext) {
        match context.get_singleton::<Self>() {
            Some(this) => (this.clone(), context),
            None => {
                let this = EE::new();
                context.add_singleton(this.clone());
                (this, context)
            }
        }
    }
}

// todo: 使用生成宏生成
// #[inject_singleton]
// impl<B, D, E> AA<B, D, E> {
//     pub fn new(b: B, c: CC, e: E) -> Self {
//         AA {
//             b,
//             c,
//             phantom: std::marker::PhantomData,
//             e,
//         }
//     }
// }
impl<B, D, E, Context, IdxB, IdxC, IdxE> Inject<Context, (IdxB, IdxC, IdxE)> for AA<B, D, E>
where
    Context: Plucker<CC, IdxC>,
    B: Inject<<Context as Plucker<CC, IdxC>>::Remainder, IdxB>,
    E: Inject<<B as Inject<<Context as Plucker<CC, IdxC>>::Remainder, IdxB>>::OutContext, IdxE>,
{
    type OutContext = <E as Inject<
        <B as Inject<<Context as Plucker<CC, IdxC>>::Remainder, IdxB>>::OutContext,
        IdxE,
    >>::OutContext;

    fn inject(context: Context) -> (Self, Self::OutContext) {
        let (c, remain) = context.pluck();
        let (b, remain) = B::inject(remain);
        let (e, remain) = E::inject(remain);

        (AA::new(b, c, e), remain)
    }
}

// 或者使用 derive 宏
// #[derive(Inject)]
// pub struct AA<B, D, E> {
//     pub b: B,
//     pub c: CC, // CC 是具体的类型,所以作为一个 instance 注入
//     #[inject(default)]
//     phantom: std::marker::PhantomData<D>,
//     pub e: E,
// }
// impl<B, D, E, Context, IdxB, IdxC, IdxE> Inject<Context, (IdxB, IdxC, IdxE)> for AA<B, D, E>
// where
//     Context: Plucker<CC, IdxC>,
//     B: Inject<<Context as Plucker<CC, IdxC>>::Remainder, IdxB>,
//     E: Inject<<B as Inject<<Context as Plucker<CC, IdxC>>::Remainder, IdxB>>::OutContext, IdxE>,
// {
//     type OutContext = <E as Inject<
//         <B as Inject<<Context as Plucker<CC, IdxC>>::Remainder, IdxB>>::OutContext,
//         IdxE,
//     >>::OutContext;

//     fn inject(context: Context) -> (Self, Self::OutContext) {
//         let (c, remain) = context.pluck();
//         let (b, remain) = B::inject(remain);
//         let (e, remain) = E::inject(remain);

//         (
//             AA {
//                 b,
//                 c,
//                 phantom: Default::default(),
//                 e,
//             },
//             remain,
//         )
//     }
// }

fn main() {
    type AAImpl = AA<BB, DD, EE>;
    let factory = TypeFactory::new().add_instance(CC {});
    let _aa: AAImpl = factory.produce();
}
