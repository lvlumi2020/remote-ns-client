use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, FnArg, ItemFn, Pat};

#[proc_macro_attribute]
pub fn emit_fn(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut input_fn = parse_macro_input!(item as ItemFn);
    let fn_ident = input_fn.sig.ident.clone();

    let arg_ident = match input_fn.sig.inputs.iter().next() {
        Some(FnArg::Typed(pat_type)) => match *pat_type.pat.clone() {
            Pat::Ident(pat_ident) => pat_ident.ident,
            _ => {
                return syn::Error::new_spanned(
                    pat_type.pat.clone(),
                    "emit_fn expects a single named argument",
                )
                .to_compile_error()
                .into()
            }
        },
        Some(FnArg::Receiver(_)) => {
            return syn::Error::new_spanned(
                &input_fn.sig,
                "emit_fn expects a free function with exactly one argument",
            )
            .to_compile_error()
            .into()
        }
        None => {
            return syn::Error::new_spanned(&input_fn.sig, "emit_fn expects exactly one argument")
                .to_compile_error()
                .into()
        }
    };

    let fn_name = fn_ident.to_string();
    let event_name = fn_name.replace('_', "-");
    let label = fn_name.replace('_', " ");
    let event_lit = syn::LitStr::new(&event_name, proc_macro2::Span::call_site());
    let label_lit = syn::LitStr::new(&label, proc_macro2::Span::call_site());
    let dbg_ident = format_ident!("{}_debug", arg_ident);

    let original_fn_name = fn_ident.to_string();
    let new_fn_name = format!("emit_{}", original_fn_name);
    let new_fn_ident = syn::Ident::new(&new_fn_name, fn_ident.span());
    input_fn.sig.ident = new_fn_ident;

    input_fn.block = Box::new(syn::parse_quote!({
        #[cfg(debug_assertions)]
        let #dbg_ident = #arg_ident.clone();
        if let Some(app) = get_app() {
            if let Err(e) = app.emit(#event_lit, #arg_ident) {
                #[cfg(debug_assertions)]
                eprintln!("Failed to emit {}: {:?}, Error: {}", #label_lit, &#dbg_ident, e);
            }
        }
    }));

    TokenStream::from(quote! { #input_fn })
}
