#[derive(Debug, Clone)]
pub struct StarImport<'a> {
    /// The level of the import. `0` indicates an absolute import.
    pub level: u32,
    /// The module being imported. `None` indicates a wildcard import.
    pub module: Option<&'a str>,
    /// Whether this is a Cython `cimport *`, whose names can shadow Python builtins.
    pub is_cython: bool,
}

impl StarImport<'_> {
    /// Returns the bundled module's builtin collision status, if it is known.
    pub(crate) fn cython_builtin_collision(
        &self,
        name: &str,
        target_version: ruff_python_ast::PythonVersion,
    ) -> Option<bool> {
        if !self.is_cython || self.level != 0 {
            return None;
        }

        self.module.and_then(|module| {
            crate::cython_includes::declares_builtin(module, name, target_version)
        })
    }
}
