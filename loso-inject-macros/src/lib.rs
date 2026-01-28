// Copyright (c) 2025
//
// SPDX-License-Identifier: MIT

use proc_macro::TokenStream;
use proc_macro_error::proc_macro_error;
use syn::{parse_macro_input, DeriveInput, ItemImpl};

mod derive_inject;
mod attribute_inject;

#[proc_macro_error]
#[proc_macro_derive(Inject, attributes(inject))]
pub fn derive_inject(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let input = derive_inject::InjectStruct::parse(input);
    let stream = input.generate_inject();
    stream.into()
}

#[proc_macro_error]
#[proc_macro_derive(InjectSingleton, attributes(inject))]
pub fn derive_inject_singleton(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let input = derive_inject::InjectStruct::parse(input);
    let stream = input.generate_inject_singleton();
    stream.into()
}

#[proc_macro_error]
#[proc_macro_attribute]
pub fn inject(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item = parse_macro_input!(item as ItemImpl);
    let impl_block = attribute_inject::InjectImplBlock::parse(item);
    impl_block.generate_inject().into()
}

#[proc_macro_error]
#[proc_macro_attribute]
pub fn inject_singleton(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let item = parse_macro_input!(item as ItemImpl);
    let impl_block = attribute_inject::InjectImplBlock::parse(item);
    impl_block.generate_inject_singleton().into()
}
