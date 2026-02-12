use proc_macro::TokenStream;
use quote::quote;
use syn::{
    Data, DeriveInput, Fields, Lit, Meta, Token, Type, parse_macro_input, punctuated::Punctuated,
};

#[proc_macro_derive(VersionedStruct, attributes(version_condition, versioned_struct))]
pub fn derive_versioned_read(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    match &input.data {
        Data::Struct(data_struct) => generate_struct_impl(name, data_struct),
        Data::Enum(data_enum) => generate_enum_impl(name, data_enum, &input.attrs),
        Data::Union(_) => syn::Error::new_spanned(name, "VersionedStruct does not support unions")
            .to_compile_error()
            .into(),
    }
}

fn generate_struct_impl(name: &syn::Ident, data_struct: &syn::DataStruct) -> TokenStream {
    let mut read_stmts = Vec::new();
    let mut size_stmts = Vec::new();

    match &data_struct.fields {
        Fields::Named(fields) => {
            for field in &fields.named {
                let field_ident = field.ident.as_ref().unwrap();
                let ty = &field.ty;
                let read_fn = type_to_reader_fn(ty);
                let mut outer_conds = Vec::new();
                let mut is_native_integer = false;
                let mut is_enum = false;

                for attr in &field.attrs {
                    if attr.path().is_ident("versioned_struct")
                        && let Ok(nested) =
                            attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
                    {
                        for nested in nested.iter() {
                            if let Meta::Path(path) = nested {
                                if path.is_ident("native_integer") {
                                    is_native_integer = true;
                                }
                                if path.is_ident("enum_type") {
                                    is_enum = true;
                                }
                            }
                        }
                    }

                    if attr.path().is_ident("version_condition")
                        && let Ok(nested) =
                            attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
                    {
                        let mut inner_conds = Vec::new();
                        for nested in &nested {
                            if let Meta::NameValue(nv) = nested
                                && let syn::Expr::Lit(expr_lit) = &nv.value
                                && let Lit::Str(litstr) = &expr_lit.lit
                            {
                                let version = litstr.value();
                                let cond = match nv
                                    .path
                                    .get_ident()
                                    .map(|i| i.to_string().to_lowercase())
                                    .as_deref()
                                {
                                    Some("less_than") => {
                                        quote! { *version <= versioned_serialization::StructVersion::from(#version) }
                                    }
                                    Some("greater_than") => {
                                        quote! { *version >= versioned_serialization::StructVersion::from(#version) }
                                    }
                                    Some("equal_to") => {
                                        quote! { *version == versioned_serialization::StructVersion::from(#version) }
                                    }
                                    Some("including_tag") => {
                                        quote! { version.tag.as_ref().map_or(false, |tag| tag == #version) }
                                    }
                                    _ => {
                                        return syn::Error::new_spanned(
                                            &nv.path,
                                            "Unsupported version condition",
                                        )
                                        .to_compile_error()
                                        .into();
                                    }
                                };
                                inner_conds.push(cond);
                            }
                        }
                        if !inner_conds.is_empty() {
                            let inner = inner_conds
                                .into_iter()
                                .reduce(|a, b| quote! { (#a && #b) })
                                .unwrap();
                            outer_conds.push(inner);
                        }
                    }
                }

                let inner_pointer_ty = extract_pointer_type(ty);

                let read_call = if is_native_integer {
                    if is_enum {
                        quote! {
                            #ty::from_u64(reader.read_nuint()?).unwrap_or_default();
                        }
                    } else {
                        quote! { reader.read_nuint()? as #ty; }
                    }
                } else if let Some(inner_ty) = inner_pointer_ty {
                    quote! {
                        {
                            fn _ensure_trait<T: versioned_serialization::VersionedReadable>() {}
                            _ensure_trait::<#inner_ty>();
                            reader.read_versioned_object_without_pos::<versioned_serialization::Pointer<#inner_ty>>()
                        }? as #ty;
                    }
                } else if is_primitive_type(ty) {
                    quote! { reader.#read_fn()? as #ty; }
                } else {
                    quote! { <#ty as versioned_serialization::VersionedReadable>::read(reader, version)? as #ty; }
                };

                if outer_conds.is_empty() {
                    read_stmts.push(quote! { instance.#field_ident = #read_call });
                    if is_native_integer {
                        size_stmts.push(quote! { size += if is32bit { 4 } else { 8 }; });
                    } else {
                        size_stmts.push(quote! { size += core::mem::size_of::<#ty>(); });
                    }
                } else {
                    let cond = outer_conds
                        .into_iter()
                        .reduce(|a, b| quote! { #a || #b })
                        .unwrap();
                    read_stmts.push(quote! {
                        if #cond {
                            instance.#field_ident = #read_call
                        }
                    });

                    let size_stmt = if is_native_integer {
                        quote! { size += if is32bit { 4 } else { 8 }; }
                    } else {
                        quote! { size += core::mem::size_of::<#ty>(); }
                    };
                    size_stmts.push(quote! {
                        if #cond {
                            #size_stmt
                        }
                    });
                }
            }
        }
        Fields::Unnamed(fields) => {
            for (idx, field) in fields.unnamed.iter().enumerate() {
                let ty = &field.ty;
                let read_fn = type_to_reader_fn(ty);
                let read_call = if is_primitive_type(ty) {
                    quote! { reader.#read_fn() }
                } else {
                    quote! { <#ty as versioned_serialization::VersionedReadable>::read(reader, version) }
                };
                let field_ident = syn::Index::from(idx);
                read_stmts.push(quote! { instance.#field_ident = #read_call?; });
                size_stmts.push(quote! { size += core::mem::size_of::<#ty>(); });
            }
        }
        Fields::Unit => {}
    }

    let expanded = quote! {
        impl versioned_serialization::VersionedReadable for #name {
            fn read(reader: &mut versioned_serialization::BinaryReader, version: &versioned_serialization::StructVersion) -> std::result::Result<Self, versioned_serialization::BinaryReaderError> {
                let mut instance = Self::default();
                #(#read_stmts)*
                Ok(instance)
            }

            fn size(version: &versioned_serialization::StructVersion, is32bit: bool) -> usize {
                let mut size = 0;
                #(#size_stmts)*
                size
            }
        }
    };

    TokenStream::from(expanded)
}

fn generate_enum_impl(
    name: &syn::Ident,
    data_enum: &syn::DataEnum,
    attrs: &[syn::Attribute],
) -> TokenStream {
    let has_only_unit_variants = data_enum
        .variants
        .iter()
        .all(|variant| matches!(variant.fields, Fields::Unit));

    if !has_only_unit_variants {
        return syn::Error::new_spanned(
            name,
            "VersionedStruct only supports enums with unit variants (no data)",
        )
        .to_compile_error()
        .into();
    }

    let repr_ty: syn::Type =
        if let Some(attr) = attrs.iter().find(|attr| attr.path().is_ident("repr")) {
            let ident: syn::Ident = attr.parse_args().unwrap();
            syn::parse_str::<syn::Type>(&ident.to_string()).unwrap()
        } else {
            syn::parse_str::<syn::Type>("u32").unwrap()
        };

    let expanded = quote! {
        impl versioned_serialization::VersionedReadable for #name {
            fn read(reader: &mut versioned_serialization::BinaryReader, version: &versioned_serialization::StructVersion) -> std::result::Result<Self, versioned_serialization::BinaryReaderError> {
                use num_traits::FromPrimitive;

                let discriminant = match stringify!(#repr_ty) {
                    "u8" => reader.read_u8()? as u64,
                    "u16" => reader.read_u16()? as u64,
                    "u32" => reader.read_u32()? as u64,
                    "u64" => reader.read_u64()?,
                    _ => return Err(versioned_serialization::BinaryReaderError::InvalidEnumDiscriminant {
                        enum_name: stringify!(#name),
                        discriminant: 0,
                    }),
                };

                let result = match stringify!(#repr_ty) {
                    "u8" => Self::from_u8(discriminant as u8),
                    "u16" => Self::from_u16(discriminant as u16),
                    "u32" => Self::from_u32(discriminant as u32),
                    "u64" => Self::from_u64(discriminant as u64),
                    _ => None,
                };

                result.ok_or_else(|| versioned_serialization::BinaryReaderError::InvalidEnumDiscriminant {
                    enum_name: stringify!(#name),
                    discriminant: discriminant as u32,
                })
            }

            fn size(version: &versioned_serialization::StructVersion, is32bit: bool) -> usize {
                std::mem::size_of::<#repr_ty>()
            }
        }
    };

    TokenStream::from(expanded)
}

fn type_to_reader_fn(ty: &syn::Type) -> proc_macro2::TokenStream {
    if let syn::Type::Path(type_path) = ty {
        if let Some(seg) = type_path.path.segments.last() {
            match seg.ident.to_string().as_str() {
                "i8" => quote! { read_i8 },
                "u8" => quote! { read_u8 },
                "i16" => quote! { read_i16 },
                "u16" => quote! { read_u16 },
                "i32" => quote! { read_i32 },
                "u32" => quote! { read_u32 },
                "i64" => quote! { read_i64 },
                "u64" => quote! { read_u64 },
                "bool" => quote! { read_bool },
                _ => quote! { #ty::read },
            }
        } else {
            quote! { #ty::read }
        }
    } else {
        quote! { #ty::read }
    }
}

fn is_primitive_type(ty: &Type) -> bool {
    matches!(
        quote!(#ty).to_string().as_str(),
        "i8" | "u8" | "i16" | "u16" | "i32" | "u32" | "i64" | "u64" | "bool"
    )
}

fn extract_pointer_type(ty: &Type) -> Option<&Type> {
    if let Type::Path(type_path) = ty
        && let Some(seg) = type_path.path.segments.last()
        && seg.ident == "Pointer"
        && let syn::PathArguments::AngleBracketed(args) = &seg.arguments
        && let Some(syn::GenericArgument::Type(inner_ty)) = args.args.first()
    {
        return Some(inner_ty);
    }
    None
}
