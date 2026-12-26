//! Rules from [flake8-tidy-imports](https://pypi.org/project/flake8-tidy-imports/).
pub(crate) mod matchers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use ruff_python_ast::{PySourceType, PythonVersion};
    use ruff_python_trivia::textwrap::dedent;
    use rustc_hash::FxHashMap;
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::registry::Rule;
    use crate::rules::flake8_tidy_imports;
    use crate::rules::flake8_tidy_imports::settings::{
        AllImports, ApiBan, ImportSelection, ImportSelector, Strictness,
    };
    use crate::settings::LinterSettings;
    use crate::source_kind::SourceKind;
    use crate::test::{test_contents, test_path, test_resource_path};

    #[test]
    fn banned_api_package() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_tidy_imports/TID/my_package/sublib/api/application.py"),
            &LinterSettings {
                flake8_tidy_imports: flake8_tidy_imports::settings::Settings {
                    banned_api: FxHashMap::from_iter([
                        (
                            "attrs".to_string(),
                            ApiBan {
                                msg: "The attrs module is deprecated.".to_string(),
                            },
                        ),
                        (
                            "my_package.sublib.protocol".to_string(),
                            ApiBan {
                                msg: "The protocol module is deprecated.".to_string(),
                            },
                        ),
                    ]),
                    ..Default::default()
                },
                namespace_packages: vec![test_resource_path(
                    "fixtures/flake8_tidy_imports/cython/TID252/my_package",
                )],
                ..LinterSettings::for_rules(vec![Rule::BannedApi])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(
        Rule::BannedApi,
        Path::new("cython/TID251.pyx"),
        "banned_api_cython_TID251_pyx"
    )]
    #[test_case(
        Rule::BannedApi,
        Path::new("cython/TID251.pxd"),
        "banned_api_cython_TID251_pxd"
    )]
    #[test_case(
        Rule::BannedModuleLevelImports,
        Path::new("cython/TID253.pyx"),
        "banned_module_level_imports_cython_TID253_pyx"
    )]
    #[test_case(
        Rule::BannedModuleLevelImports,
        Path::new("cython/TID253.pxd"),
        "banned_module_level_imports_cython_TID253_pxd"
    )]
    fn cython(rule_code: Rule, path: &Path, snapshot: &str) -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_tidy_imports").join(path),
            &LinterSettings {
                flake8_tidy_imports: flake8_tidy_imports::settings::Settings {
                    banned_api: FxHashMap::from_iter([(
                        "cython".to_string(),
                        ApiBan {
                            msg: "Use Cython imports only where needed.".to_string(),
                        },
                    )]),
                    banned_module_level_imports: vec!["os".to_string()],
                    ..Default::default()
                },
                ..LinterSettings::for_rules([rule_code])
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn relative_imports_cython() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_tidy_imports/TID/my_package/sublib/api/application.pyx"),
            &LinterSettings {
                namespace_packages: vec![Path::new("my_package").to_path_buf()],
                flake8_tidy_imports: flake8_tidy_imports::settings::Settings {
                    ban_relative_imports: Strictness::Parents,
                    ..Default::default()
                },
                ..LinterSettings::for_rule(Rule::RelativeImports)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ban_parent_imports() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_tidy_imports/TID252.py"),
            &LinterSettings {
                flake8_tidy_imports: flake8_tidy_imports::settings::Settings {
                    ban_relative_imports: Strictness::Parents,
                    ..Default::default()
                },
                ..LinterSettings::for_rules(vec![Rule::RelativeImports])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ban_all_imports() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_tidy_imports/TID252.py"),
            &LinterSettings {
                flake8_tidy_imports: flake8_tidy_imports::settings::Settings {
                    ban_relative_imports: Strictness::All,
                    ..Default::default()
                },
                ..LinterSettings::for_rules(vec![Rule::RelativeImports])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn ban_parent_imports_package() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_tidy_imports/TID/my_package/sublib/api/application.py"),
            &LinterSettings {
                flake8_tidy_imports: flake8_tidy_imports::settings::Settings {
                    ban_relative_imports: Strictness::Parents,
                    ..Default::default()
                },
                namespace_packages: vec![Path::new("my_package").to_path_buf()],
                ..LinterSettings::for_rules(vec![Rule::RelativeImports])
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn lazy_import_mismatch() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_tidy_imports/TID254.py"),
            &LinterSettings {
                flake8_tidy_imports: flake8_tidy_imports::settings::Settings {
                    require_lazy: ImportSelector::Selection(ImportSelection::Imports(vec![
                        "typing".to_string(),
                        "foo".to_string(),
                        "email".to_string(),
                        "bar".to_string(),
                        "starry".to_string(),
                        "collections".to_string(),
                        "pkg".to_string(),
                    ])),
                    ..Default::default()
                },
                ..LinterSettings::for_rule(Rule::LazyImportMismatch)
                    .with_target_version(PythonVersion::PY315)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn lazy_import_mismatch_all() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_tidy_imports/TID254.py"),
            &LinterSettings {
                flake8_tidy_imports: flake8_tidy_imports::settings::Settings {
                    require_lazy: ImportSelector::Selection(ImportSelection::All(AllImports::All)),
                    ..Default::default()
                },
                ..LinterSettings::for_rule(Rule::LazyImportMismatch)
                    .with_target_version(PythonVersion::PY315)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    /// Test that `__lazy_modules__` properly handles relative imports.
    ///
    /// In this example, `.` resolves to `mypackage`, so both `helper` and `func` are imported from
    /// modules that have been declared lazy. As with other lazy imports, the full module path has
    /// to match, so `mypackage.sub` is _not_ lazy.
    #[test_case("mymodule.py")]
    #[test_case("__init__.py")]
    fn declared_lazy_relative_imports(filename: &str) {
        let source_kind = SourceKind::Python {
            code: dedent(
                r#"
                __lazy_modules__ = ["mypackage", "mypackage.sub.utils"]
                from . import helper
                from .sub.utils import func
                from .sub import eager

                helper()
                func()
                eager()
                "#,
            )
            .to_string(),
            source_type: PySourceType::Python,
        };

        let (diagnostics, _) = test_contents(
            &source_kind,
            &Path::new("mypackage").join(filename),
            &LinterSettings {
                namespace_packages: vec![Path::new("mypackage").to_path_buf()],
                ..LinterSettings::for_rule(Rule::LazyImportImmediatelyResolved)
                    .with_target_version(PythonVersion::PY315)
            },
        );
        assert_diagnostics!(
            format!("declared_lazy_relative_imports_{filename}"),
            diagnostics
        );
    }
}
