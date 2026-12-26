//! Rules from [pep8-naming](https://pypi.org/project/pep8-naming/).
pub(crate) mod helpers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use anyhow::Result;
    use rustc_hash::FxHashMap;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::rules::pep8_naming::settings::IgnoreNames;
    use crate::rules::{flake8_import_conventions, pep8_naming};
    use crate::test::test_path;
    use crate::{assert_diagnostics, settings};

    #[test_case(Rule::InstanceMethodReceiverNotNamedSelf, Path::new("N805.py"))]
    #[test_case(Rule::CamelCaseImportedAsAcronym, Path::new("N817.py"))]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/mod with spaces/__init__.py")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/mod with spaces/file.py")
    )]
    #[test_case(Rule::InvalidModuleName, Path::new("N999/module/flake9/__init__.py"))]
    #[test_case(Rule::InvalidModuleName, Path::new("N999/module/MODULE/__init__.py"))]
    #[test_case(Rule::InvalidModuleName, Path::new("N999/module/MODULE/file.py"))]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/mod-with-dashes/__init__.py")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/valid_name/__init__.py")
    )]
    #[test_case(Rule::InvalidModuleName, Path::new("N999/module/no_module/test.txt"))]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/valid_name/file-with-dashes.py")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/valid_name/__main__.py")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/invalid_name/0001_initial.py")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/valid_name/__setup__.py")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/valid_name/file-with-dashes")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("N999/module/invalid_name/import.py")
    )]
    #[test_case(Rule::NonCamelCaseClassName, Path::new("cython/N801.pyx"))]
    #[test_case(Rule::NonLowercaseFunctionName, Path::new("cython/N802.pyx"))]
    #[test_case(Rule::NonLowercaseParameterName, Path::new("cython/N803.pyx"))]
    #[test_case(Rule::ClassMethodReceiverNotNamedCls, Path::new("cython/N804.pyx"))]
    #[test_case(Rule::InstanceMethodReceiverNotNamedSelf, Path::new("cython/N805.pyx"))]
    #[test_case(Rule::NonLowercaseVariableInFunction, Path::new("cython/N806.pyx"))]
    #[test_case(Rule::DunderFunctionName, Path::new("cython/N807.pyx"))]
    #[test_case(Rule::ConstantImportedAsNonConstant, Path::new("cython/N811.pyx"))]
    #[test_case(Rule::LowercaseImportedAsNonLowercase, Path::new("cython/N812.pyx"))]
    #[test_case(Rule::CamelCaseImportedAsLowercase, Path::new("cython/N813.pyx"))]
    #[test_case(Rule::CamelCaseImportedAsConstant, Path::new("cython/N814.pyx"))]
    #[test_case(Rule::MixedCaseVariableInClassScope, Path::new("cython/N815.pyx"))]
    #[test_case(Rule::MixedCaseVariableInGlobalScope, Path::new("cython/N816.pyx"))]
    #[test_case(Rule::CamelCaseImportedAsAcronym, Path::new("cython/N817.pyx"))]
    #[test_case(Rule::ExceptionClassWithoutErrorSuffix, Path::new("cython/N818.pyx"))]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/mod-with-dashes/__init__.pxd")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/mod with spaces/__init__.pyx")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/mod-with-dashes/file-with-dashes.pyx")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/mod-with-dashes/BadName.pxd")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/valid_name/valid_module.pyx")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/valid_name/valid_module.pxd")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/valid_name/file-with-dashes.pxi")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/CythonOnlyBadPackage/__init__.pyx")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/CythonOnlyBadPackage/BadModule.pyx")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/CythonOnlyBadPackage/BadModule.pxd")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/PxdOnlyBadPackage/__init__.pxd")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/PxdOnlyBadPackage/BadModule.pyx")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/cython_only_valid_package/__init__.pyx")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/cython_only_valid_package/valid_module.pyx")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/cython_only_valid_package/valid_module.pxd")
    )]
    #[test_case(
        Rule::InvalidModuleName,
        Path::new("cython/N999/no_package/NotInPackage.pyx")
    )]
    #[test_case(Rule::NonLowercaseFunctionName, Path::new("cython/declarations.pxd"))]
    #[test_case(Rule::NonLowercaseParameterName, Path::new("cython/declarations.pxd"))]
    #[test_case(
        Rule::ClassMethodReceiverNotNamedCls,
        Path::new("cython/declarations.pxd")
    )]
    #[test_case(
        Rule::InstanceMethodReceiverNotNamedSelf,
        Path::new("cython/declarations.pxd")
    )]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("pep8_naming").join(path).as_path(),
            &settings::LinterSettings {
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test]
    fn camelcase_imported_as_incorrect_convention() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pep8_naming").join("N817.py").as_path(),
            &settings::LinterSettings {
                flake8_import_conventions: flake8_import_conventions::settings::Settings {
                    aliases: FxHashMap::from_iter([(
                        "xml.etree.ElementTree".to_string(),
                        "XET".to_string(),
                    )]),
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(Rule::CamelCaseImportedAsAcronym)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn classmethod_decorators() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pep8_naming").join("N805.py").as_path(),
            &settings::LinterSettings {
                pep8_naming: pep8_naming::settings::Settings {
                    classmethod_decorators: vec![
                        "classmethod".to_string(),
                        "pydantic.validator".to_string(),
                        "expression".to_string(),
                    ],
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(Rule::InstanceMethodReceiverNotNamedSelf)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test]
    fn staticmethod_decorators() -> Result<()> {
        let diagnostics = test_path(
            Path::new("pep8_naming").join("N805.py").as_path(),
            &settings::LinterSettings {
                pep8_naming: pep8_naming::settings::Settings {
                    staticmethod_decorators: vec![
                        "staticmethod".to_string(),
                        "thisisstatic".to_string(),
                    ],
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(Rule::InstanceMethodReceiverNotNamedSelf)
            },
        )?;
        assert_diagnostics!(diagnostics);
        Ok(())
    }

    #[test_case(Rule::InvalidModuleName, "N999/badAllowed/__init__.py")]
    fn ignore_names(rule_code: Rule, path: &str) -> Result<()> {
        let snapshot = format!("ignore_names_{}_{path}", rule_code.name());
        let diagnostics = test_path(
            PathBuf::from_iter(["pep8_naming", "ignore_names", path]).as_path(),
            &settings::LinterSettings {
                pep8_naming: pep8_naming::settings::Settings {
                    ignore_names: IgnoreNames::from_patterns([
                        "*allowed*".to_string(),
                        "*Allowed*".to_string(),
                        "*ALLOWED*".to_string(),
                        "BA".to_string(),
                    ])
                    .unwrap(),
                    ..Default::default()
                },
                ..settings::LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
