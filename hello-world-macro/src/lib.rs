use darling::FromMeta;
use proc_macro::TokenStream;
use proc_macro2::Ident;
use proc_macro2::TokenStream as TokenStream2;
use quote::{quote, ToTokens};
use serde_json::Value;
use syn::{parse_macro_input, ItemStruct, LitStr};


#[derive(Debug, FromMeta)]
#[darling(derive_syn_parse)]
struct ConstMacroArgs {
    const_type: LitStr,
    const_value: LitStr,
}


#[proc_macro_attribute]
pub fn as_constant_structs(args: TokenStream, input: TokenStream) -> TokenStream {
    let args: ConstMacroArgs = match syn::parse(args) {
        Ok(v) => v,
        Err(e) => { return e.to_compile_error().into(); }
    };

    let item_struct = parse_macro_input!(input as ItemStruct);
    let name = item_struct.ident.clone();
    if !item_struct.fields.is_empty() {
        return syn::Error::new_spanned(&item_struct.fields,
                                       "This macro can only be applied to Zero-Sized Types.")
            .to_compile_error()
            .into();
    }

    let maybe_output = match args.const_type.value().as_str() {
        "struct" => {
            process_struct(args.const_value, item_struct, name)
        }
        _ => return  syn::Error::new_spanned(args.const_type,
                                             "Unknown const_type. ")
            .to_compile_error()
            .into()
    };

    let output = match maybe_output {
        Ok(value) => value,
        Err(e) => return e. to_compile_error().into(),
    };

    output.into()
}

fn process_struct(json_lit: LitStr, item_struct: ItemStruct, name: Ident) -> Result<TokenStream2, syn::Error> {
    let json_str = json_lit.value();
    let _: Value = match serde_json::from_str(&json_str) {
        Ok(v) => { v },
        Err(e) => {
            let error_msg = format!("Failed to parse JSON: {}", e);
            return Err(syn::Error::new_spanned(json_lit, error_msg));
        }
    };

    let constant_value = json_lit.to_token_stream();

    let output = quote! {
        #item_struct

        impl<'de> serde::Deserialize<'de> for #name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let constant: serde_json::Value = serde_json::from_str(#constant_value).unwrap();
                let incoming  = serde_json::Value::deserialize(deserializer)?;

                if incoming.eq(&constant){
                    Ok(#name)
                } else {
                    Err(serde::de::Error::custom(format!("expected {}, found {}", constant, incoming)))
                }
            }
        }

        impl serde::Serialize for #name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                let constant: serde_json::Value = serde_json::from_str(#constant_value).unwrap();
                constant.serialize(serializer)
            }
        }
    };

    Ok(output)
}