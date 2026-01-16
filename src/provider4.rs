use frunk::indices::Here;

pub trait Dependency<Context, Mark, Index>: Sized {
    type OutContext;

    fn build(context: Context) -> Self::OutContext;
}

pub trait Build {
    type Depens;

    fn __new(deps: Self::Depens) -> Self;
}

fn aa() {
    let a = frunk::hlist![];
    let c = CC::build(a);
}

struct Factory<H> {
    inner: H,
}

impl<H> Factory<H> {
    fn produce<T, M, I>(self) -> T
    where
        T: Dependency<H, M, I>,
    {
        todo!()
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

struct Inited;

impl<Context> Dependency<Context, Inited, Here> for CC {
    type OutContext = Context;

    fn build(context: Context) -> Self::OutContext {
        context
    }
}

impl Build for CC {
    type Depens = ();

    fn __new(deps: Self::Depens) -> Self {
        Self {}
    }
}
