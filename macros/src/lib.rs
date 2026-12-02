//! The derive macro of [`laravel-template-engine`](https://docs.rs/laravel-template-engine).
//! Use it through that crate: `laravel_template_engine::TemplateData`.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Data, DeriveInput, Expr, ExprLit, Fields, Lit, LitStr, Meta, Path, parse_macro_input};

/// Describes a struct's fields to the template engine. With `key`, the struct is also a template
/// type that the engine finds on its own. See the `laravel-template-engine` crate.
#[proc_macro_derive(TemplateData, attributes(template))]
pub fn derive_template_data(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input).unwrap_or_else(syn::Error::into_compile_error).into()
}

#[derive(Default)]
struct TypeOptions {
    key: Option<LitStr>,
    description: Option<LitStr>,
    example: Option<Path>,
    defaults: Option<Path>,
}

#[derive(Default)]
struct FieldOptions {
    description: Option<LitStr>,
}

fn expand(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let name = &input.ident;
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "TemplateData doesn't support generic structs",
        ));
    }
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            input,
            "TemplateData can only be derived for structs",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            input,
            "TemplateData needs a struct with named fields",
        ));
    };

    let options = type_options(input)?;
    let mut described = Vec::new();
    for field in &fields.named {
        let (rename, skip) = serde_field(field)?;
        if skip {
            continue;
        }
        let ident = field.ident.as_ref().expect("named field");
        let field_name = rename.unwrap_or_else(|| ident.to_string().trim_start_matches("r#").to_owned());
        let description = field_options(field)?
            .description
            .map_or_else(|| quote!(""), |d| quote!(#d));
        let ty = &field.ty;
        described.push(quote! {
            ::laravel_template_engine::Field::new(
                #field_name,
                #description,
                <#ty as ::laravel_template_engine::Describe>::describe(),
            )
        });
    }

    let describe = quote! {
        impl ::laravel_template_engine::Describe for #name {
            fn describe() -> ::laravel_template_engine::Node {
                ::laravel_template_engine::Node::Object(::std::vec![#(#described),*])
            }
        }
    };

    let Some(key) = options.key else {
        if let Some(path) = options.example.as_ref().or(options.defaults.as_ref()) {
            return Err(syn::Error::new_spanned(
                path,
                "`example` and `defaults` need `key = \"...\"`",
            ));
        }
        return Ok(describe);
    };
    let Some(example) = options.example else {
        return Err(syn::Error::new_spanned(
            &key,
            "a template type needs `example = path::to::fn`: the data its preview and test sends use",
        ));
    };
    let description = options.description.map_or_else(|| quote!(""), |d| quote!(#d));
    let defaults = options.defaults.map_or_else(
        || quote!(::std::vec::Vec::new()),
        |path| quote!(::std::iter::IntoIterator::into_iter(#path()).collect()),
    );

    Ok(quote! {
        #describe

        impl ::laravel_template_engine::TemplateType for #name {
            const KEY: &'static str = #key;
            const DESCRIPTION: &'static str = #description;

            fn example() -> Self {
                #example()
            }

            fn defaults() -> ::std::vec::Vec<::laravel_template_engine::DefaultTemplate> {
                #defaults
            }
        }

        ::laravel_template_engine::__private::inventory::submit! {
            ::laravel_template_engine::__private::Registration::of::<#name>()
        }
    })
}

fn type_options(input: &DeriveInput) -> syn::Result<TypeOptions> {
    let mut options = TypeOptions::default();
    for attr in input.attrs.iter().filter(|a| a.path().is_ident("template")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("key") {
                let key: LitStr = meta.value()?.parse()?;
                if key.value().trim().is_empty() {
                    return Err(syn::Error::new_spanned(&key, "a template type's key can't be empty"));
                }
                options.key = Some(key);
            } else if meta.path.is_ident("description") {
                options.description = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("example") {
                options.example = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("defaults") {
                options.defaults = Some(meta.value()?.parse()?);
            } else {
                return Err(meta.error("expected `key`, `description`, `example` or `defaults`"));
            }
            Ok(())
        })?;
    }
    Ok(options)
}

fn field_options(field: &syn::Field) -> syn::Result<FieldOptions> {
    let mut options = FieldOptions::default();
    for attr in field.attrs.iter().filter(|a| a.path().is_ident("template")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("description") {
                options.description = Some(meta.value()?.parse()?);
                Ok(())
            } else {
                Err(meta.error("expected `description = \"...\"`"))
            }
        })?;
    }
    Ok(options)
}

/// Reads `#[serde(rename = "..")]` and `#[serde(skip)]`/`skip_serializing`, so the described
/// names are the ones templates see.
fn serde_field(field: &syn::Field) -> syn::Result<(Option<String>, bool)> {
    let mut rename = None;
    let mut skip = false;
    for attr in field.attrs.iter().filter(|a| a.path().is_ident("serde")) {
        let Meta::List(list) = &attr.meta else { continue };
        list.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                if let Ok(value) = meta.value() {
                    let expr: Expr = value.parse()?;
                    if let Expr::Lit(ExprLit {
                        lit: Lit::Str(name), ..
                    }) = expr
                    {
                        rename = Some(name.value());
                    }
                }
            } else if meta.path.is_ident("skip") || meta.path.is_ident("skip_serializing") {
                skip = true;
            } else if meta.input.peek(syn::Token![=]) {
                let _: Expr = meta.value()?.parse()?;
            } else if meta.input.peek(syn::token::Paren) {
                let content;
                syn::parenthesized!(content in meta.input);
                let _: TokenStream2 = content.parse()?;
            }
            Ok(())
        })?;
    }
    Ok((rename, skip))
}
