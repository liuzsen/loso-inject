// Copyright (c) 2025
//
// SPDX-License-Identifier: MIT

use proc_macro_error::abort;
use quote::quote;
use syn::{
    DeriveInput, GenericParam, Generics, Ident, Type, TypeParam, WherePredicate, parse_quote,
    spanned::Spanned, visit::Visit,
};

pub struct InjectStruct {
    name: Ident,
    struct_kind: StructKind,
    fields: Vec<InjectField>,
    generics: Generics,
}

pub struct InjectField {
    name: Option<Ident>,
    ty: Type,
    kind: InjectFieldKind,
}

enum InjectFieldKind {
    Default,
    Instance,
    InstanceClone,
    Transient,
}

/// Visitor to check if a type contains any of the struct's generic parameters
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

fn parse_field(field: &syn::Field, generics: &Generics) -> InjectField {
    let attrs = &field.attrs;

    // Collect struct's generic parameter names
    let mut generic_params = std::collections::HashSet::new();
    for param in &generics.params {
        if let GenericParam::Type(type_param) = param {
            generic_params.insert(type_param.ident.to_string());
        }
    }

    let mut filed_kind = None;

    for attr in attrs.iter() {
        if attr.path().is_ident("inject") {
            let _ = attr.parse_nested_meta(|meta| {
                let Some(ident) = meta.path.get_ident() else {
                    abort!(attr, "expected identifier");
                };
                match &*ident.to_string() {
                    "default" => filed_kind = Some(InjectFieldKind::Default),
                    "instance_clone" => filed_kind = Some(InjectFieldKind::InstanceClone),
                    "instance" => filed_kind = Some(InjectFieldKind::Instance),
                    _ => abort!(attr, "expected `default`, `instance_clone`, or `instance`"),
                }

                Ok(())
            });
        }
    }
    let kind = match filed_kind {
        Some(v) => v,
        None => {
            // Check if field type contains struct's generic parameters
            let mut checker = GenericParamChecker {
                generic_params: &generic_params,
                found_generic: false,
            };
            checker.visit_type(&field.ty);

            if checker.found_generic {
                InjectFieldKind::Transient
            } else {
                InjectFieldKind::Instance
            }
        }
    };

    InjectField {
        name: field.ident.clone(),
        ty: field.ty.clone(),
        kind,
    }
}

impl InjectStruct {
    pub fn parse(derive_input: DeriveInput) -> Self {
        let struct_kind;
        let struct_fields;
        match &derive_input.data {
            syn::Data::Struct(data_struct) => match &data_struct.fields {
                syn::Fields::Named(fields) => {
                    struct_kind = StructKind::Named;
                    struct_fields = fields
                        .named
                        .iter()
                        .map(|f| parse_field(f, &derive_input.generics))
                        .collect::<Vec<_>>();
                }
                syn::Fields::Unnamed(fields) => {
                    struct_kind = StructKind::Unnamed;
                    struct_fields = fields
                        .unnamed
                        .iter()
                        .map(|f| parse_field(f, &derive_input.generics))
                        .collect::<Vec<_>>();
                }
                syn::Fields::Unit => {
                    struct_kind = StructKind::Unit;
                    struct_fields = Vec::new();
                }
            },
            syn::Data::Enum(..) => {
                abort!(derive_input, "Enum data is not supported");
            }
            syn::Data::Union(..) => {
                abort!(derive_input, "Union is not supported");
            }
        }

        Self {
            name: derive_input.ident.clone(),
            struct_kind,
            fields: struct_fields,
            generics: derive_input.generics.clone(),
        }
    }
}

impl InjectFieldKind {
    /// Returns `true` if the inject field kind is [`Default`].
    ///
    /// [`Default`]: InjectFieldKind::Default
    #[must_use]
    fn is_default(&self) -> bool {
        matches!(self, Self::Default)
    }
}

impl InjectStruct {
    pub fn generate_inject_singleton(self) -> proc_macro2::TokenStream {
        let type_name = &self.name;
        let mut generics = self.generics.clone();
        let mut index_generics = vec![];

        // Step 1: Add index generic parameters for each non-default field
        for (index, field) in self.fields.iter().enumerate() {
            if field.kind.is_default() {
                continue;
            }

            let name_suffix = field
                .name
                .as_ref()
                .map(|n| n.to_string())
                .unwrap_or(index.to_string());

            let index_param = Ident::new(&format!("__Idx{}", name_suffix), field.ty.span());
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

        // Step 3: Generate field injection expressions and predicates
        let mut exprs = Vec::new();
        let mut field_names = Vec::new();
        let mut non_default_index = 0;

        for (index, field) in self.fields.iter().enumerate() {
            let field_ty = &field.ty;
            let field_name = field.name.clone().unwrap_or_else(|| {
                Ident::new(&format!("_{index}"), proc_macro2::Span::call_site())
            });
            field_names.push(field_name.clone());

            match field.kind {
                InjectFieldKind::Default => {
                    exprs.push(quote! {
                        let #field_name = Default::default();
                    });
                }
                InjectFieldKind::Instance | InjectFieldKind::InstanceClone => {
                    let index_param = &index_generics[index];
                    let predicate: WherePredicate = parse_quote! {
                        __Context: frunk::hlist::Selector<#field_ty, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    exprs.push(quote! {
                        let #field_name = frunk::hlist::Selector::get(&context).clone();
                    });
                }
                InjectFieldKind::Transient => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;

                    // For singleton injection, all non-default fields must be injected
                    // with OutContext = Context to maintain context type invariance
                    let predicate: WherePredicate = parse_quote! {
                        #field_ty: loso_inject::Inject<__Context, #index_param, OutContext = __Context>
                    };
                    where_clause.predicates.push(predicate);

                    exprs.push(quote! {
                        let (#field_name, mut context) = <#field_ty>::inject(context);
                    });
                }
            }
        }

        // Step 4: Generate struct construction
        let this_init = match self.struct_kind {
            StructKind::Named => {
                quote! {
                    Self {
                        #(#field_names,)*
                    }
                }
            }
            StructKind::Unnamed => {
                quote! {
                    Self(#(#field_names,)*)
                }
            }
            StructKind::Unit => {
                quote! {
                    Self {}
                }
            }
        };

        let (impl_generics, _ty_generics, where_clause) = generics.split_for_impl();
        let ty_generics = self.generics.split_for_impl().1;

        // Step 5: Generate final impl with singleton check/store logic
        let stream = quote! {
            const _: () = {
                use loso_inject::Inject;

                impl #impl_generics Inject<__Context, #index_generic_tuple> for #type_name #ty_generics #where_clause {
                    type OutContext = __Context;

                    fn inject(mut context: __Context) -> (Self, Self::OutContext) {
                        match context.get_singleton::<Self>() {
                            Some(this) => (this.clone(), context),
                            None => {
                                #(#exprs)*
                                let this = #this_init;
                                context.add_singleton(this.clone());
                                (this, context)
                            }
                        }
                    }
                }
            };
        };
        stream
    }

    pub fn generate_inject(self) -> proc_macro2::TokenStream {
        let type_name = &self.name;
        let mut generics = self.generics.clone();
        let mut index_generics = vec![];
        for (index, field) in self.fields.iter().enumerate() {
            if field.kind.is_default() {
                continue;
            }

            let name_suffix = field
                .name
                .as_ref()
                .map(|n| n.to_string())
                .unwrap_or(index.to_string());

            let index = Ident::new(&format!("__Idx{}", name_suffix), field.ty.span());
            let index_generic = GenericParam::Type(TypeParam::from(index));

            generics.params.push(index_generic.clone());
            index_generics.push(index_generic);
        }

        let context_generic = Ident::new("__Context", proc_macro2::Span::call_site());
        let context_generic = GenericParam::Type(TypeParam::from(context_generic.clone()));
        generics.params.push(context_generic.clone());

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
        let mut field_names = Vec::new();
        let mut non_default_index = 0;
        for (index, field) in self.fields.iter().enumerate() {
            let field_ty = &field.ty;
            let field_name = field.name.clone().unwrap_or_else(|| {
                Ident::new(&format!("_{index}"), proc_macro2::Span::call_site())
            });
            field_names.push(field_name.clone());
            match field.kind {
                InjectFieldKind::Default => {
                    exprs.push(quote! {
                        let #field_name = Default::default();
                    });
                }
                InjectFieldKind::Instance => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;
                    let predicate: WherePredicate = parse_quote! {
                        #last_context: frunk::hlist::Plucker<#field_ty, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    last_context = quote! {
                        <#last_context as frunk::hlist::Plucker<#field_ty, #index_param>>::Remainder
                    };
                    exprs.push(quote! {
                        let (#field_name, context) = frunk::hlist::Plucker::pluck(context);
                    });
                }
                InjectFieldKind::InstanceClone => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;
                    let predicate: WherePredicate = parse_quote! {
                        #last_context: frunk::hlist::Selector<#field_ty, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    // Note: last_context is NOT updated for Selector
                    exprs.push(quote! {
                        let #field_name = frunk::hlist::Selector::get(&context).clone();
                    });
                }
                InjectFieldKind::Transient => {
                    let index_param = &index_generics[non_default_index];
                    non_default_index += 1;
                    let predicate: WherePredicate = parse_quote! {
                        #field_ty: loso_inject::Inject<#last_context, #index_param>
                    };
                    where_clause.predicates.push(predicate);
                    last_context = quote! {
                        <#field_ty as loso_inject::Inject<#last_context, #index_param>>::OutContext
                    };
                    exprs.push(quote! {
                        let (#field_name, context) = <#field_ty>::inject(context);
                    });
                }
            }
        }
        let this_init = match self.struct_kind {
            StructKind::Named => {
                quote! {
                    Self {
                        #(#field_names,)*
                    }
                }
            }
            StructKind::Unnamed => {
                quote! {
                    Self(#(#field_names,)*)
                }
            }
            StructKind::Unit => {
                quote! {
                    Self {}
                }
            }
        };

        let (impl_generics, _ty_generics, where_clause) = generics.split_for_impl();
        let ty_generics = self.generics.split_for_impl().1;
        let stream = quote! {
            const _: () = {
                use loso_inject::Inject;

                impl #impl_generics Inject<#context_generic, #index_generic_tuple> for #type_name #ty_generics #where_clause {
                    type OutContext = #last_context;

                    fn inject(context: #context_generic) -> (Self, Self::OutContext) {
                        #(#exprs)*
                        (
                            #this_init,
                            context,
                        )
                    }
                }
            };
        };
        stream
    }
}

enum StructKind {
    Named,
    Unnamed,
    Unit,
}
