//! RPC error types

/// Primary RPC error type
#[derive(Debug, thiserror::Error, thiserror_ext::Construct, thiserror_ext::Arc)]
#[thiserror_ext(newtype(name = RpcError))]
pub enum RpcErrorKind {
    /// IO Error
    #[error(transparent)]
    #[construct(skip)]
    Io(#[from] std::io::Error),
}

/// [`RpcError`] [`Result`] alias
pub type RpcResult<T> = Result<T, RpcError>;
