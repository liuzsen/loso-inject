use proc_macro::TokenStream;

#[proc_macro_derive(Inject)]
pub fn derive_inject(input: TokenStream) -> TokenStream {
    input
}

#[proc_macro_derive(InjectSingleton)]
pub fn derive_inject_singleton(input: TokenStream) -> TokenStream {
    input
}
