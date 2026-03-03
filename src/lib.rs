//! This crate provides an attribute proc-macro that desugars an `async fn` into a
//! plain `fn` that returns a, possibly bounded, [`impl Future`](Future). `async fn`
//! syntax is typically easier to read and less verbose, but makes it difficult to
//! customize the bounds of the returned [`Future`]. Without this attribute, it is
//! generally necessary to rewrite such a function as a plain `fn` returning an
//! [`impl Future`](Future), in order to explicitly provide bounds. This trait exists
//! to allow use of the `async fn` syntax and still be able to provide explicit bounds.
//!
//! This attribute can be applied to any kind of `async fn`, including free functions,
//! inherent methods, and both required and provided trait methods in trait defnitions
//! and trait `impl`s.
//!
//! Note that `rustdoc` will show functions in their desugarded form.
//!
//! # Examples
//! ```
//! # use async_bounds::async_bounds;
//! #[async_bounds(Send)]
//! async fn func() -> i32 {
//!     42
//! }
//! ```
//!
//! The attribute expands the above to:
//! ```
//! fn func() -> impl Future<Output = i32> + Send {
//!     async { 42 }
//! }
//! ```
//!
//! It is also possible to provide no bounds, or multiple bounds:
//! ```
//! # use async_bounds::async_bounds;
//! #[async_bounds]
//! async fn non_send() -> i32 {
//!     42
//! }
//!
//! #[async_bounds(Send + '_)]
//! async fn send_with_liftime(value: &i32) -> &i32 {
//!     value
//! }
//! ```
//!
//! The above functions expand to:
//! ```
//! fn non_send() -> impl Future<Output = i32> {
//!     async { 42 }
//! }
//!
//! fn send_with_liftime(value: &i32) -> impl Future<Output = &i32> + Send + '_ {
//!     async move { value }
//! }
//! ```

use proc_macro2::TokenStream;
use quote::quote;
use syn::parse::{Parse, ParseStream, Result};
use syn::{Block, ImplItemFn, ItemFn, ReturnType, Token, TraitItemFn, Type, parse_macro_input};

enum AnyFn {
    Free(ItemFn),
    Impl(ImplItemFn),
    Trait(TraitItemFn),
}

impl Parse for AnyFn {
    fn parse(input: ParseStream) -> Result<Self> {
        if let Ok(trait_fn) = input.parse::<TraitItemFn>() {
            Ok(AnyFn::Trait(trait_fn))
        } else if let Ok(impl_fn) = input.parse::<ImplItemFn>() {
            Ok(AnyFn::Impl(impl_fn))
        } else {
            Ok(AnyFn::Free(input.parse()?))
        }
    }
}

/// Attribute to declare bounds on the [`Future`] returned by an `async` function.
///
/// This attribute desugars an `async fn` into a plain `fn` that returns a, possibly
/// bounded, [`impl Future`](Future). `async fn` syntax is typically easier to read
/// and less verbose, but makes it difficult to customize the bounds of the returned
/// [`Future`]. Without this attribute, it is generally necessary to rewrite such a
/// function as a plain `fn` returning an [`impl Future`](Future), in order to
/// explicitly provide bounds. This trait exists to allow use of the `async fn`
/// syntax and still be able to provide explicit bounds.
///
/// This attribute can be applied to any kind of `async fn`, including free functions,
/// inherent methods, and both required and provided trait methods in trait defnitions
/// and trait `impl`s.
///
/// Note that `rustdoc` will show functions in their desugarded form.
///
/// # Examples
/// ```
/// # use async_bounds::async_bounds;
/// #[async_bounds(Send)]
/// async fn func() -> i32 {
///     42
/// }
/// ```
///
/// The attribute expands the above to:
/// ```
/// fn func() -> impl Future<Output = i32> + Send {
///     async { 42 }
/// }
/// ```
///
/// It is also possible to provide no bounds, or multiple bounds:
/// ```
/// # use async_bounds::async_bounds;
/// #[async_bounds]
/// async fn non_send() -> i32 {
///     42
/// }
///
/// #[async_bounds(Send + '_)]
/// async fn send_with_liftime(value: &i32) -> &i32 {
///     value
/// }
/// ```
///
/// The above functions expand to:
/// ```
/// fn non_send() -> impl Future<Output = i32> {
///     async { 42 }
/// }
///
/// fn send_with_liftime(value: &i32) -> impl Future<Output = &i32> + Send + '_ {
///     async move { value }
/// }
/// ```
#[proc_macro_attribute]
pub fn async_bounds(
    args: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let bounds: TokenStream = args.into();

    match parse_macro_input!(item as AnyFn) {
        AnyFn::Free(f) => free_async_bounds(f, bounds),
        AnyFn::Impl(f) => impl_async_bounds(f, bounds),
        AnyFn::Trait(f) => trait_async_bounds(f, bounds),
    }
}

fn free_async_bounds(mut f: ItemFn, bounds: TokenStream) -> proc_macro::TokenStream {
    if f.sig.asyncness.is_none() {
        return quote! {
            ::core::compile_error!("expected async fn")
        }
        .into();
    }

    f.sig.asyncness = None;

    let block: proc_macro::TokenStream = {
        let block = &f.block;
        quote! {
            { async move #block }
        }
    }
    .into();
    *f.block = parse_macro_input!(block as Block);

    let (arrow, ty) = match &f.sig.output {
        ReturnType::Default => {
            let ty = if bounds.is_empty() {
                quote! { impl ::core::future::Future<Output = ()> }
            } else {
                quote! { impl ::core::future::Future<Output = ()> + #bounds }
            };
            (<Token![->]>::default(), ty)
        }
        ReturnType::Type(arrow, ty) => {
            let ty = if bounds.is_empty() {
                quote! { impl ::core::future::Future<Output = #ty> }
            } else {
                quote! { impl ::core::future::Future<Output = #ty> + #bounds }
            };
            (*arrow, ty)
        }
    };
    let ty: proc_macro::TokenStream = ty.into();
    let ty = parse_macro_input!(ty as Type);

    f.sig.output = ReturnType::Type(arrow, Box::new(ty));

    quote::ToTokens::to_token_stream(&f).into()
}

fn impl_async_bounds(mut f: ImplItemFn, bounds: TokenStream) -> proc_macro::TokenStream {
    if f.sig.asyncness.is_none() {
        return quote! {
            ::core::compile_error!("expected async fn")
        }
        .into();
    }

    f.sig.asyncness = None;

    let block: proc_macro::TokenStream = {
        let block = &f.block;
        quote! {
            { async move #block }
        }
    }
    .into();
    let block = parse_macro_input!(block as Block);
    f.block = block;

    let (arrow, ty) = match &f.sig.output {
        ReturnType::Default => {
            let ty = if bounds.is_empty() {
                quote! { impl ::core::future::Future<Output = ()> }
            } else {
                quote! { impl ::core::future::Future<Output = ()> + #bounds }
            };
            (<Token![->]>::default(), ty)
        }
        ReturnType::Type(arrow, ty) => {
            let ty = if bounds.is_empty() {
                quote! { impl ::core::future::Future<Output = #ty> }
            } else {
                quote! { impl ::core::future::Future<Output = #ty> + #bounds }
            };
            (*arrow, ty)
        }
    };
    let ty: proc_macro::TokenStream = ty.into();
    let ty = parse_macro_input!(ty as Type);

    f.sig.output = ReturnType::Type(arrow, Box::new(ty));

    quote::ToTokens::to_token_stream(&f).into()
}

fn trait_async_bounds(mut f: TraitItemFn, bounds: TokenStream) -> proc_macro::TokenStream {
    if f.sig.asyncness.is_none() {
        return quote! {
            ::core::compile_error!("expected async fn")
        }
        .into();
    }

    f.sig.asyncness = None;

    let block = if let Some(block) = &f.default {
        let block: proc_macro::TokenStream = quote! {
            { async move #block }
        }
        .into();

        Some(parse_macro_input!(block as Block))
    } else {
        None
    };
    f.default = block;

    let (arrow, ty) = match &f.sig.output {
        ReturnType::Default => {
            let ty = if bounds.is_empty() {
                quote! { impl ::core::future::Future<Output = ()> }
            } else {
                quote! { impl ::core::future::Future<Output = ()> + #bounds }
            };
            (<Token![->]>::default(), ty)
        }
        ReturnType::Type(arrow, ty) => {
            let ty = if bounds.is_empty() {
                quote! { impl ::core::future::Future<Output = #ty> }
            } else {
                quote! { impl ::core::future::Future<Output = #ty> + #bounds }
            };
            (*arrow, ty)
        }
    };
    let ty: proc_macro::TokenStream = ty.into();
    let ty = parse_macro_input!(ty as Type);

    f.sig.output = ReturnType::Type(arrow, Box::new(ty));

    quote::ToTokens::to_token_stream(&f).into()
}
