// Declaraciones FFI de Win32 a mano (cero crates externos).
// Todo el `unsafe` de la app vive en este modulo y en ffi/safe.rs.
// Las firmas se deducen de los headers del Windows SDK 10.0.26100.0
// (C:\Program Files (x86)\Windows Kits\10\include\10.0.26100.0\um\*).

use crate::ffi::structs::*;

pub mod consts;
pub mod safe;
pub mod structs;

pub use consts::*;
pub use safe::*;
pub use structs::*;
