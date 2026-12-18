//! Wrapper around [`qubit::Router`] for dependency decoupling

use std::{cell::Cell, path::Path, sync::Arc};

use parking_lot::Mutex;

/// Cloneable router wrapper
#[derive(Clone)]
pub struct CutesharkRouter<Ctx>(Arc<Mutex<Cell<qubit::Router<Ctx>>>>);

impl<Ctx> CutesharkRouter<Ctx>
where
    Ctx: 'static + Clone + Send + Sync,
{
    fn extract(self) -> qubit::Router<Ctx> {
        let extracted = {
            let cell = self.0.lock();
            cell.take()
        };
        let _ = Arc::into_inner(self.0);
        extracted
    }

    /// Create new instance
    pub fn new() -> Self {
        Self::wrap(qubit::Router::<Ctx>::new())
    }

    /// Wrap existing [`qubit::Router<Ctx>`]
    pub fn wrap(router: qubit::Router<Ctx>) -> Self {
        Self(Arc::new(Mutex::new(Cell::new(router))))
    }

    /// Add handler, returning cloned self for chaining
    pub fn add_handler<F, MSig>(&self, handler: F) -> Self
    where
        F: qubit::QubitHandler<Ctx, MSig>,
    {
        let cell = self.0.lock();
        let inner = cell.take();
        cell.set(inner.handler(handler));
        self.clone()
    }

    /// Nest router, return cloned self for chaining
    pub fn nest_router(&self, prefix: impl Into<String>, child: impl Into<Self>) -> Self {
        let child = child.into();
        let prefix = prefix.into();
        let extracted = child.extract();
        let cell = self.0.lock();
        let inner = cell.take();
        cell.set(inner.nest(prefix, extracted));
        self.clone()
    }

    /// Return typescript bindings as string
    pub fn generate_bindings(
        &self,
        backend: impl qubit::Backend<Vec<u8>>,
    ) -> crate::Result<String> {
        let cell = self.0.lock();
        let inner = cell.take();
        let result = inner.as_codegen().generate_type(backend)?;
        cell.set(inner);
        Ok(result)
    }

    /// Write typescript bindings to the specified file
    pub fn write_bindings(
        &self,
        output_path: impl AsRef<Path>,
        backend: impl qubit::Backend<std::fs::File>,
    ) -> crate::Result<()> {
        let cell = self.0.lock();
        let inner = cell.take();
        inner.as_codegen().write_type(output_path, backend)?;
        cell.set(inner);
        Ok(())
    }
}

impl<Ctx> From<qubit::Router<Ctx>> for CutesharkRouter<Ctx>
where
    Ctx: 'static + Clone + Send + Sync,
{
    fn from(value: qubit::Router<Ctx>) -> Self {
        Self::wrap(value)
    }
}
