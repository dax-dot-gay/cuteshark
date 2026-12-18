#![warn(missing_docs)]

//! Multi-transport RPC implementation

pub mod error;
pub mod router;

pub(crate) use error::RpcResult as Result;
