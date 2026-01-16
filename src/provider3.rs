use frunk::{
    HCons, HList, HNil,
    hlist::{HList, Plucker, Selector},
    indices::Here,
};

pub trait Injectable<Context, Mark, Index>: Sized {
    type OutContext;

    fn inject(context: Context) -> (Self, Self::OutContext);
}

fn aa() {
    let a = frunk::hlist![CC {}];
    let f = Factory { inner: a };
    let a: AA = f.produce();

    let f = frunk::hlist![];
    let b = BB::inject(f);

    let f = Factory::new();
    let f = f.add_instance(CC {});
    // let c: CC = f.produce();
}

struct Factory<H> {
    inner: H,
}

impl Factory<HNil> {
    pub fn new() -> Factory<HNil> {
        Factory { inner: HNil }
    }
}

impl<H> Factory<H> {
    pub fn produce<T, M, I>(self) -> T
    where
        T: Injectable<H, M, I>,
    {
        T::inject(self.inner).0
    }

    pub fn add_instance<T>(mut self, instance: T) -> Factory<HCons<T, H>>
    where
        H: HList,
    {
        let inner = self.inner.prepend(instance);
        Factory { inner: inner }
    }
}

trait FactoryTrait<T, M, I> {
    fn produce(self) -> T;
}

impl<H, T, M, I> FactoryTrait<T, M, I> for Factory<H>
where
    T: Injectable<H, M, I>,
{
    fn produce(self) -> T {
        T::inject(self.inner).0
    }
}

struct AA {
    // transient
    b: BB,
    // instance
    c: CC,
    // transient
    d: DD,
}

struct BB {
    dd: DD,
}

struct CC {}

#[derive(Clone)]
struct DD {}

impl<Context, Index> Injectable<Context, UnInited, Index> for CC {
    type OutContext = Context;

    fn inject(context: Context) -> (Self, Self::OutContext) {
        (Self {}, context)
    }
}

impl<Context, Mark, Index> Injectable<Context, Mark, Index> for BB
where
    DD: Injectable<Context, Mark, Index>,
{
    type OutContext = <DD as Injectable<Context, Mark, Index>>::OutContext;

    fn inject(context: Context) -> (Self, Self::OutContext) {
        let (dd, out) = DD::inject(context);
        (Self { dd }, out)
    }
}

impl<ContextInput, MB, MD, IB, ID, IGetC> Injectable<ContextInput, (MB, MD), (IB, ID, IGetC)> for AA
where
    ContextInput: Plucker<CC, IGetC>,
    BB: Injectable<<ContextInput as Plucker<CC, IGetC>>::Remainder, MB, IB>,
    DD: Injectable<
            <BB as Injectable<<ContextInput as Plucker<CC, IGetC>>::Remainder, MB, IB>>::OutContext,
            MD,
            ID,
        >,
{
    type OutContext = <DD as Injectable<
        <BB as Injectable<<ContextInput as Plucker<CC, IGetC>>::Remainder, MB, IB>>::OutContext,
        MD,
        ID,
    >>::OutContext;

    fn inject(context: ContextInput) -> (Self, Self::OutContext) {
        let (c, remain) = context.pluck();

        let (b, b_out) = BB::inject(remain);

        let (d, d_out) = DD::inject(b_out);
        let this = Self { b, c, d };

        (this, d_out)
    }
}

struct UnInited;

impl Injectable<HNil, UnInited, Here> for DD {
    type OutContext = HList!(Self);

    fn inject(context: HNil) -> (Self, Self::OutContext) {
        todo!()
    }
}

impl<H, T> Injectable<HList!(H, T), UnInited, Here> for DD {
    type OutContext = HList!(Self, H, T);

    fn inject(context: HList!(H, T)) -> (Self, Self::OutContext) {
        let this = Self {};
        let new = context.prepend(this.clone());
        (this, new)
    }
}

struct Inited;

impl<HL, I> Injectable<HL, Inited, I> for DD
where
    HL: Selector<DD, I> + HList,
{
    type OutContext = HL;

    fn inject(context: HL) -> (Self, Self::OutContext) {
        let this = context.get().clone();
        (this, context)
    }
}
