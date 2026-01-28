// Copyright (c) 2025
//
// SPDX-License-Identifier: MIT

use proc_macro_error::abort;
use quote::quote;
use syn::{
    GenericParam, Generics, Ident, ItemImpl, Type, TypeParam, WherePredicate, parse_quote,
    spanned::Spanned, visit::Visit,
};

pub struct InjectImplBlock {
    type_name: Ident,
    type_generics: Generics,
    constructor: ConstructorFn,
    original_impl: ItemImpl,
}

struct ConstructorFn {
    name: Ident,
    params: Vec<ConstructorParam>,
}

struct ConstructorParam {
    name: Ident,
    ty: Type,
    kind: InjectParamKind,
}

enum InjectParamKind {
    Default,
    Instance,
    InstanceClone,
    Transient,
}

/// Visitor to check if a type contains any of the impl's generic parameters
struct GenericParamChecker<'a> {
    generic_params: &'a std::collections::HashSet<String>,
    found_generic: bool,
}

impl<'a> Visit<'_> for GenericParamChecker<'a> {
    fn visit_path(&mut self, path: &syn::Path) {
        if let Some(segment) = path.segments.first() {
            if self.generic_params.contains(&segment.ident.to_string()) {
                self.found_generic = true;
            }
        }
        syn::visit::visit_path(self, path);
    }
}

fn parse_param(param: &syn::FnArg, generics: &Generics) -> ConstructorParam {
    let (param_name, param_ty, attrs) = match param {
        syn::FnArg::Typed(pat_type) => {
            let param_name = match &*pat_type.pat {
                syn::Pat::Ident(ident) => ident.ident.clone(),
                _ => abort!(pat_type, "Parameter must be a simple identifier"),
            };
            (param_name, (*pat_type.ty).clone(), &pat_type.attrs)
        }
        syn::FnArg::Receiver(_) => {
            abort!(param, "Constructor cannot have self parameter");
        }
    };

    // Collect impl's generic parameter names
    let mut generic_params = std::collections::HashSet::new();
    for param in &generics.params {
        if let GenericParam::Type(type_param) = param {
            generic_params.insert(type_param.ident.to_string());
        }
    }

    // Check for inject attributes using a clear pattern
    let mut kind = None;

    for attr in attrs.iter() {
        match attr.path().get_ident().map(|i| i.to_string()) {
            Some(ident) if ident == "default" => {
                kind = Some(InjectParamKind::Default);
                break;
            }
            Some(ident) if ident == "instance_clone" => {
                kind = Some(InjectParamKind::InstanceClone);
                break;
            }
            Some(ident) if ident == "instance" => {
                kind = Some(InjectParamKind::Instance);
                break;
            }
            _ => continue,
        }
    }

    let kind = match kind {
        Some(k) => k,
        None => {
            // Check if parameter type contains impl's generic parameters
            let mut checker = GenericParamChecker {
                generic_params: &generic_params,
                found_generic: false,
            };
            checker.visit_type(&param_ty);

            if checker.found_generic {
                InjectParamKind::Transient
            } else {
                InjectParamKind::Instance
            }
        }
    };

    ConstructorParam {
        name: param_name,
        ty: param_ty,
        kind,
    }
}

impl InjectImplBlock {
    pub fn parse(item_impl: ItemImpl) -> Self {
        // Extract type name and generics from impl block
        let type_path = match &*item_impl.self_ty {
            syn::Type::Path(type_path) => &type_path.path,
            _ => abort!(item_impl.self_ty, "Expected type path in impl block"),
        };

        let type_name = type_path
            .segments
            .last()
            .map(|seg| seg.ident.clone())
            .unwrap();

        let type_generics = item_impl.generics.clone();

        // Validate and extract constructor method
        let mut methods = Vec::new();
        for item in &item_impl.items {
            if let syn::ImplItem::Fn(method) = item {
                methods.push(method);
            }
        }

        if methods.is_empty() {
            abort!(
                item_impl,
                "Impl block for injection must contain at least one method"
            );
        }

        if methods.len() > 1 {
            abort!(
                item_impl,
                "Impl block for injection must contain exactly one method (found {})",
                methods.len()
            );
        }

        let method = &methods[0];

        // Validate method returns Self
        let returns_self = match &method.sig.output {
            syn::ReturnType::Type(_, return_type) => {
                if let Type::Path(type_path) = &**return_type {
                    type_path.path.is_ident("Self")
                } else {
                    false
                }
            }
            _ => false,
        };

        if !returns_self {
            abort!(
                method.sig.output,
                "Constructor must return `Self`, found: {:?}",
                method.sig.output
            );
        }

        // Validate method doesn't take self
        let has_self = method
            .sig
            .inputs
            .iter()
            .any(|arg| matches!(arg, syn::FnArg::Receiver(_)));
        if has_self {
            abort!(method.sig.inputs, "Constructor cannot have self parameter");
        }

        // Parse parameters
        let params = method
            .sig
            .inputs
            .iter()
            .map(|p| parse_param(p, &type_generics))
            .collect();

        // Clean macro-specific attributes from the impl block
        let mut clean_impl = item_impl.clone();

        // The impl block has exactly one method (validated earlier)
        if let Some(syn::ImplItem::Fn(method)) = clean_impl.items.first_mut() {
            for input in &mut method.sig.inputs {
                if let syn::FnArg::Typed(pat_type) = input {
                    // Remove attributes that are only for macro expansion
                    pat_type.attrs.retain(|attr| {
                        !attr.path().is_ident("default")
                            && !attr.path().is_ident("instance_clone")
                            && !attr.path().is_ident("instance")
                    });
                }
            }
        }

        Self {
            type_name,
            type_generics,
            constructor: ConstructorFn {
                name: method.sig.ident.clone(),
                params,
            },
            original_impl: clean_impl,
        }
    }
}

impl InjectParamKind {
    #[must_use]
    fn is_default(&self) -> bool {
        matches!(self, Self::Default)
    }
}

impl InjectImplBlock {
    pub fn generate_inject(self) -> proc_macro2::TokenStream {
        let type_name = &self.type_name;
        let constructor_name = &self.constructor.name;
        let mut generics = self.type_generics.clone();
        let mut index_generics = vec![];

        // Step 1: Add index generic parameters for each non-default parameter
        for param in &self.constructor.params {
            if param.kind.is_default() {
                continue;
            }

            let name_suffix = param.name.to_string();

            let index_param = Ident::new(&format!("__Idx{}", name_suffix), param.ty.span());
            let index_generic = GenericParam::Type(TypeParam::from(index_param));

            generics.params.push(index_generic.clone());
            index_generics.push(index_generic);
        }

        // Add Context generic parameter
        let context_generic = Ident::new("__Context", proc_macro2::Span::call_site());
        let context_generic = GenericParam::Type(TypeParam::from(context_generic.clone()));
        generics.params.push(context_generic.clone());

        // Create index tuple type
        let index_generic_tuple: Type = if index_generics.len() > 0 {
            parse_quote! {
                (#(#index_generics),*)
            }
        } else {
            parse_quote!(frunk::indices::Here)
        };

        let where_clause = generics.make_where_clause();
        let mut last_context = quote! {__Context};
        let mut exprs = Vec::new();
        let mut param_names = Vec::new();
        let mut non_default_index = 0;

        for param in &self.constructor.params {
            let param_ty = &param.ty;
            let param_name = &param.name;
            param_names.push(param_name.clone());

            match param.kind {
                InjectParamKind::Default => {
                    exprs.push(quote! {
                        let #param_name = Default::default();
                    });
                }
                InjectParamKind::Instance => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;

                    let predicate: WherePredicate = parse_quote! {
                        #last_context: frunk::hlist::Plucker<#param_ty, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    last_context = quote! {
                        <#last_context as frunk::hlist::Plucker<#param_ty, #index_param>>::Remainder
                    };
                    exprs.push(quote! {
                        let (#param_name, context) = frunk::hlist::Plucker::pluck(context);
                    });
                }
                InjectParamKind::InstanceClone => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;

                    let predicate: WherePredicate = parse_quote! {
                        #last_context: frunk::hlist::Selector<#param_ty, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    // Note: last_context is NOT updated for Selector
                    exprs.push(quote! {
                        let #param_name = frunk::hlist::Selector::get(&context).clone();
                    });
                }
                InjectParamKind::Transient => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;

                    let predicate: WherePredicate = parse_quote! {
                        #param_ty: loso_inject::Inject<#last_context, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    last_context = quote! {
                        <#param_ty as loso_inject::Inject<#last_context, #index_param>>::OutContext
                    };
                    exprs.push(quote! {
                        let (#param_name, context) = <#param_ty>::inject(context);
                    });
                }
            }
        }

        // Generate constructor call
        let constructor_call = quote! {
            Self::#constructor_name(#(#param_names),*)
        };

        let (impl_generics, _ty_generics, where_clause) = generics.split_for_impl();
        let ty_generics = self.type_generics.split_for_impl().1;

        let original_impl = &self.original_impl;

        let stream = quote! {
            #original_impl

            const _: () = {
                use loso_inject::Inject;

                impl #impl_generics Inject<#context_generic, #index_generic_tuple> for #type_name #ty_generics #where_clause {
                    type OutContext = #last_context;

                    fn inject(context: #context_generic) -> (Self, Self::OutContext) {
                        #(#exprs)*
                        (
                            #constructor_call,
                            context,
                        )
                    }
                }
            };
        };
        stream
    }

    pub fn generate_inject_singleton(self) -> proc_macro2::TokenStream {
        let type_name = &self.type_name;
        let constructor_name = &self.constructor.name;
        let mut generics = self.type_generics.clone();
        let mut index_generics = vec![];

        // Step 1: Add index generic parameters for each non-default parameter
        for param in &self.constructor.params {
            if param.kind.is_default() {
                continue;
            }

            let name_suffix = param.name.to_string();

            let index_param = Ident::new(&format!("__Idx{}", name_suffix), param.ty.span());
            let index_generic = GenericParam::Type(TypeParam::from(index_param));

            generics.params.push(index_generic.clone());
            index_generics.push(index_generic);
        }

        // Add Context generic parameter
        let context_generic = Ident::new("__Context", proc_macro2::Span::call_site());
        let context_generic_param = GenericParam::Type(TypeParam::from(context_generic.clone()));
        generics.params.push(context_generic_param);

        // Create index tuple type
        let index_generic_tuple: Type = if index_generics.len() > 0 {
            parse_quote! {
                (#(#index_generics),*)
            }
        } else {
            parse_quote!(frunk::indices::Here)
        };

        let where_clause = generics.make_where_clause();

        // Step 2: Add singleton-specific where clause predicates
        // Self must be Clone + 'static
        let self_predicate: WherePredicate = parse_quote! {
            Self: Clone + 'static
        };
        where_clause.predicates.push(self_predicate);

        // Context must implement SingletonContainer
        let context_predicate: WherePredicate = parse_quote! {
            __Context: loso_inject::SingletonContainer
        };
        where_clause.predicates.push(context_predicate);

        // Step 3: Generate parameter injection expressions and predicates
        let mut exprs = Vec::new();
        let mut param_names = Vec::new();
        let mut non_default_index = 0;

        for param in &self.constructor.params {
            let param_ty = &param.ty;
            let param_name = &param.name;
            param_names.push(param_name.clone());

            match param.kind {
                InjectParamKind::Default => {
                    exprs.push(quote! {
                        let #param_name = Default::default();
                    });
                }
                InjectParamKind::Instance => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;

                    let predicate: WherePredicate = parse_quote! {
                        __Context: frunk::hlist::Selector<#param_ty, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    exprs.push(quote! {
                        let #param_name = frunk::hlist::Selector::get(&context).clone();
                    });
                }
                InjectParamKind::InstanceClone => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;

                    let predicate: WherePredicate = parse_quote! {
                        __Context: frunk::hlist::Selector<#param_ty, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    exprs.push(quote! {
                        let #param_name = frunk::hlist::Selector::get(&context).clone();
                    });
                }
                InjectParamKind::Transient => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;

                    // For singleton injection, all non-default fields must be injected
                    // with OutContext = Context to maintain context type invariance
                    let predicate: WherePredicate = parse_quote! {
                        #param_ty: loso_inject::Inject<__Context, #index_param, OutContext = __Context>
                    };
                    where_clause.predicates.push(predicate);

                    exprs.push(quote! {
                        let (#param_name, mut context) = <#param_ty>::inject(context);
                    });
                }
            }
        }

        // Generate constructor call
        let constructor_call = quote! {
            Self::#constructor_name(#(#param_names),*)
        };

        let (impl_generics, _ty_generics, where_clause) = generics.split_for_impl();
        let ty_generics = self.type_generics.split_for_impl().1;

        let original_impl = &self.original_impl;

        // Step 5: Generate final impl with singleton check/store logic
        let stream = quote! {
            #original_impl

            const _: () = {
                use loso_inject::Inject;

                impl #impl_generics Inject<__Context, #index_generic_tuple> for #type_name #ty_generics #where_clause {
                    type OutContext = __Context;

                    fn inject(mut context: __Context) -> (Self, Self::OutContext) {
                        match context.get_singleton::<Self>() {
                            Some(instance) => (instance.clone(), context),
                            None => {
                                #(#exprs)*
                                let instance = #constructor_call;
                                context.add_singleton(instance.clone());
                                (instance, context)
                            }
                        }
                    }
                }
            };
        };
        stream
    }
}
