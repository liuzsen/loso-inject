use proc_macro::TokenStream;
use proc_macro_error::proc_macro_error;
use syn::{DeriveInput, parse_macro_input};

mod inject;

#[proc_macro_derive(Inject, attributes(inject))]
#[proc_macro_error]
pub fn derive_inject(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let input = inject::InjectStruct::parse(input);
    let stream = input.generate_inject();
    stream.into()
}

#[proc_macro_derive(InjectSingleton, attributes(inject))]
pub fn derive_inject_singleton(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let input = inject::InjectStruct::parse(input);
    let stream = input.generate_inject_singleton();
    stream.into()
}
