//! Auto-generated protocol types — **not part of the public API**.
//!
//! This module is crate-private. Its layout, item visibility, and
//! naming may change at any time without notice.
//!
//! Public callers reach the generated types through the stable
//! re-export modules at the crate root:
//!
//! - [`crate::session_events`] for session event payload types
//! - [`crate::rpc`] for JSON-RPC request/response types and typed
//!   namespace builders
//!
//! Generated from the Copilot protocol JSON Schemas by `scripts/codegen/rust.ts`.
#![allow(missing_docs)]
#![allow(rustdoc::bare_urls)]

// Use the declaration order for both the struct and its positional codec.
macro_rules! wire_struct {
    ($(
        $(#[$attr:meta])*
        $vis:vis struct $name:ident {
            $($(#[$field_attr:meta])* $key:literal $(if $when:ident)? => $field_vis:vis $field:ident: $ty:ty,)+
        }
    )+) => {$(
        $(#[$attr])*
        #[derive(Debug, Clone, Default)]
        $vis struct $name {
            $($(#[$field_attr])* $field_vis $field: $ty,)+
        }
        $crate::record_serde::wire_record!($name { $($field: $key $(if $when)?,)+ });
    )+};
}

// Each name still owns its struct and codec. Pass the common attributes and
// fields as token trees so their repetition counts are independent of names.
macro_rules! shared_wire_struct {
    (@one [$($attrs:tt)*] $($item:tt)*) => { wire_struct! { $($attrs)* $($item)* } };
    (@names $attrs:tt $fields:tt $($vis:vis struct $name:ident),+) => {
        $(shared_wire_struct!(@one $attrs $vis struct $name $fields);)+
    };
    ($($(#[$attr:meta])* $($vis:vis struct $name:ident),+ { $($fields:tt)* })+) => {
        $(shared_wire_struct!(@names [$(#[$attr])*] { $($fields)* } $($vis struct $name),+);)+
    };
}

macro_rules! constant_enum {
    ($($(#[$attr:meta])* $vis:vis enum $name:ident { $variant:ident => $wire:literal })+) => {$(
        $(#[$attr])*
        #[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
        $vis enum $name {
            #[serde(rename = $wire)]
            #[default]
            $variant,
        }
        $crate::enum_serde::wire_tag!($name, $wire);
    )+};
}

// Keep serialization and the decoder's numeric indices in the same wire order.
macro_rules! closed_enum {
    ($(
        $(#[$attr:meta])*
        $vis:vis enum $name:ident {
            $($(#[$doc:meta])* $variant:ident => $wire:literal,)*
        }
    )+) => {$(
        $(#[$attr])*
        #[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
        $vis enum $name {
            $(
                $(#[$doc])*
                #[serde(rename = $wire)]
                $variant,
            )*
            /// Unknown variant for forward compatibility.
            #[default]
            #[serde(other)]
            Unknown,
        }
        $crate::enum_serde::wire_enum! { $name, $($wire => $variant,)* }
    )+};
}

// Apply the same warning to every type in an experimental batch.
macro_rules! experimental_wire {
    ($codec:ident; $($(#[$attr:meta])* $vis:vis $kind:ident $name:ident $body:tt)+) => {
        $codec! { $(
            $(#[$attr])*
            #[doc = experimental_type_docs!()]
            $vis $kind $name $body
        )+ }
    };
}

// Keep each constant's documentation tied to its actual wire value.
macro_rules! rpc_names {
    ($($vis:vis const $name:ident: &str = $wire:literal;)*) => {$(
        #[doc = concat!(" `", $wire, "`")]
        $vis const $name: &str = $wire;
    )*};
}

macro_rules! session_path {
    ($($part:literal),+) => {
        (concat!("session" $(, ".", $part)+), &[$($part),+])
    };
}

// Each accessor and its borrowed view share one visibility, field and namespace path.
macro_rules! rpc_children {
    ($parent:ident<$lt:lifetime>, $holder:ident: $ty:ty;
        $($vis:vis fn $name:ident(&self) -> $child:ident<$borrow:lifetime> = $path:literal;)+
    ) => {
        impl<$lt> $parent<$lt> {
            $(
                #[doc = concat!(" `", $path, "` sub-namespace.")]
                $vis fn $name(&self) -> $child<$borrow> {
                    $child { $holder: self.$holder }
                }
            )+
        }
        $(
            #[doc = concat!(" `", $path, "` RPCs.")]
            #[derive(Clone, Copy)]
            $vis struct $child<$borrow> {
                pub(crate) $holder: &$borrow $ty,
            }
        )+
    };
}

// Use the same wire name for dispatch and rustdoc. Host transport helpers
// supply their own call so cancellation still runs through the client.
macro_rules! rpc_methods {
    (@call $dispatch:ident $receiver:expr, [$arg:ident] => $wire:literal) => {
        $dispatch($receiver, $wire, $arg)
    };
    (@call $dispatch:ident $receiver:expr, [] => $wire:literal) => {
        $dispatch($receiver, $wire, EmptyParams {})
    };
    (@call $dispatch:ident $receiver:expr, $args:tt $(=> $wire:literal)? { $custom:expr }) => { $custom };
    ($dispatch:ident($holder:ident); $(
        $(#[$summary:meta])*
        $(params $params:literal)?
        $(returns $returns:literal)?
        $(notes { $(#[$note:meta])* })?
        $(experimental($kind:ident))?
        pub $(($scope:ident))? async fn $name:ident(&$this:ident $(, $arg:ident: $ty:ty)*) -> $result:ty
            $(=> $wire:literal)? $(, discard $ignored:ty)? $({ $custom:expr })?;
    )+) => {$(
        $(#[$summary])*
        $(
            ///
            #[doc = concat!(" Wire method: `", $wire, "`.")]
        )?
        $(
            ///
            /// # Parameters
            ///
            #[doc = concat!(" * `params` - ", $params)]
        )?
        $(
            ///
            /// # Returns
            ///
            #[doc = concat!(" ", $returns)]
        )?
        $(#[doc = experimental_api_docs!($kind)])?
        $($(#[$note])*)?
        pub $(($scope))? async fn $name(&$this $(, $arg: $ty)*) -> $result {
            rpc_methods!(@call $dispatch $this.$holder, [$($arg),*] $(=> $wire)? $({ $custom })?)
                .await$(.map(|_: $ignored| ()))?
        }
    )+};
}

pub mod api_types;
#[cfg(feature = "local-runtime")]
pub(crate) mod cli_api_types;
#[cfg(feature = "local-runtime")]
pub(crate) mod cli_rpc;
pub mod lifecycle_diagnostics;
pub mod rpc;
pub mod session_events;

// Re-export session event types at the module root — no conflicts with
// hand-written types. API types are kept namespaced under `api_types::`
// because some names (Tool, ModelCapabilities, etc.) overlap with the
// hand-written SDK API types in `types.rs`.
#[allow(unused_imports)]
pub use session_events::*;
