//! Rules from [flake8-use-pathlib](https://pypi.org/project/flake8-use-pathlib/).
pub(crate) mod helpers;
pub(crate) mod rules;
pub(crate) mod violations;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use ruff_python_ast::PythonVersion;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::settings;
    use crate::settings::types::PreviewMode;
    use crate::test::test_path;
    use crate::{assert_diagnostics, assert_diagnostics_diff};

    #[test_case(Path::new("full_name.py"))]
    #[test_case(Path::new("import_as.py"))]
    #[test_case(Path::new("import_from_as.py"))]
    #[test_case(Path::new("import_from.py"))]
    fn rules(path: &Path) -> Result<()> {
        let snapshot = format!("{}", path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_use_pathlib").join(path).as_path(),
            &settings::LinterSettings::for_rules(vec![
                Rule::OsPathAbspath,
                Rule::OsChmod,
                Rule::OsMkdir,
                Rule::OsMakedirs,
                Rule::OsRename,
                Rule::OsReplace,
                Rule::OsRmdir,
                Rule::OsRemove,
                Rule::OsUnlink,
                Rule::OsGetcwd,
                Rule::OsPathExists,
                Rule::OsPathExpanduser,
                Rule::OsPathIsdir,
                Rule::OsPathIsfile,
                Rule::OsPathIslink,
                Rule::OsReadlink,
                Rule::OsStat,
                Rule::OsPathIsabs,
                Rule::OsPathJoin,
                Rule::OsPathBasename,
                Rule::OsPathDirname,
                Rule::OsPathSamefile,
                Rule::OsPathSplitext,
                Rule::BuiltinOpen,
            ]),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::BuiltinOpen, Path::new("PTH123.py"))]
    #[test_case(Rule::PathConstructorCurrentDirectory, Path::new("PTH201.py"))]
    #[test_case(Rule::OsPathGetsize, Path::new("PTH202.py"))]
    #[test_case(Rule::OsPathGetsize, Path::new("PTH202_2.py"))]
    #[test_case(Rule::OsPathGetatime, Path::new("PTH203.py"))]
    #[test_case(Rule::OsPathGetmtime, Path::new("PTH204.py"))]
    #[test_case(Rule::OsPathGetctime, Path::new("PTH205.py"))]
    #[test_case(Rule::InvalidPathlibWithSuffix, Path::new("PTH210.py"))]
    #[test_case(Rule::InvalidPathlibWithSuffix, Path::new("PTH210_1.py"))]
    #[test_case(Rule::PyPath, Path::new("cython/py_path_1.pyx"))]
    #[test_case(Rule::BuiltinOpen, Path::new("cython/PTH123.pyx"))]
    #[test_case(Rule::PathConstructorCurrentDirectory, Path::new("cython/PTH201.pyx"))]
    #[test_case(Rule::OsPathGetsize, Path::new("cython/PTH202.pyx"))]
    #[test_case(Rule::OsPathGetatime, Path::new("cython/PTH203.pyx"))]
    #[test_case(Rule::OsPathGetmtime, Path::new("cython/PTH204.pyx"))]
    #[test_case(Rule::OsPathGetctime, Path::new("cython/PTH205.pyx"))]
    #[test_case(Rule::OsSepSplit, Path::new("cython/PTH206.pyx"))]
    #[test_case(Rule::Glob, Path::new("cython/PTH207.pyx"))]
    #[test_case(Rule::OsListdir, Path::new("cython/PTH208.pyx"))]
    #[test_case(Rule::InvalidPathlibWithSuffix, Path::new("cython/PTH210.pyx"))]
    #[test_case(Rule::OsSymlink, Path::new("cython/PTH211.pyx"))]
    #[test_case(Rule::BuiltinOpen, Path::new("cython/PTH123_star.pyx"))]
    fn rules_pypath(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_use_pathlib").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::InvalidPathlibWithSuffix, Path::new("PTH210.py"))]
    #[test_case(Rule::InvalidPathlibWithSuffix, Path::new("PTH210_1.py"))]
    fn deferred_annotations_diff(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!(
            "deferred_annotations_diff_{}_{}",
            rule_code.name(),
            path.to_string_lossy()
        );
        assert_diagnostics_diff!(
            snapshot,
            Path::new("flake8_use_pathlib").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code)
                .with_target_version(PythonVersion::PY313),
            &settings::LinterSettings::for_rule(rule_code)
                .with_target_version(PythonVersion::PY314),
        );
        Ok(())
    }

    #[test_case(Path::new("full_name.py"))]
    #[test_case(Path::new("import_as.py"))]
    #[test_case(Path::new("import_from_as.py"))]
    #[test_case(Path::new("import_from.py"))]
    fn preview_rules(path: &Path) -> Result<()> {
        let snapshot = format!("preview_{}", path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_use_pathlib").join(path).as_path(),
            &settings::LinterSettings {
                preview: PreviewMode::Enabled,
                ..settings::LinterSettings::for_rules(vec![
                    Rule::OsPathAbspath,
                    Rule::OsChmod,
                    Rule::OsMkdir,
                    Rule::OsMakedirs,
                    Rule::OsRename,
                    Rule::OsReplace,
                    Rule::OsRmdir,
                    Rule::OsRemove,
                    Rule::OsUnlink,
                    Rule::OsGetcwd,
                    Rule::OsPathExists,
                    Rule::OsPathExpanduser,
                    Rule::OsPathIsdir,
                    Rule::OsPathIsfile,
                    Rule::OsPathIslink,
                    Rule::OsReadlink,
                    Rule::OsStat,
                    Rule::OsPathIsabs,
                    Rule::OsPathJoin,
                    Rule::OsPathBasename,
                    Rule::OsPathDirname,
                    Rule::OsPathSamefile,
                    Rule::OsPathSplitext,
                    Rule::BuiltinOpen,
                ])
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::BuiltinOpen, Path::new("PTH123.py"))]
    #[test_case(Rule::PathConstructorCurrentDirectory, Path::new("PTH201.py"))]
    #[test_case(Rule::OsPathGetsize, Path::new("PTH202.py"))]
    #[test_case(Rule::OsPathGetsize, Path::new("PTH202_2.py"))]
    #[test_case(Rule::OsPathGetatime, Path::new("PTH203.py"))]
    #[test_case(Rule::OsPathGetmtime, Path::new("PTH204.py"))]
    #[test_case(Rule::OsPathGetctime, Path::new("PTH205.py"))]
    fn preview_flake8_use_pathlib(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("preview__{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_use_pathlib").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code).with_preview_mode(),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::OsPathAbspath, Path::new("PTH100.pyx"))]
    #[test_case(Rule::OsChmod, Path::new("PTH101.pyx"))]
    #[test_case(Rule::OsMkdir, Path::new("PTH102.pyx"))]
    #[test_case(Rule::OsMakedirs, Path::new("PTH103.pyx"))]
    #[test_case(Rule::OsRename, Path::new("PTH104.pyx"))]
    #[test_case(Rule::OsReplace, Path::new("PTH105.pyx"))]
    #[test_case(Rule::OsRmdir, Path::new("PTH106.pyx"))]
    #[test_case(Rule::OsRemove, Path::new("PTH107.pyx"))]
    #[test_case(Rule::OsUnlink, Path::new("PTH108.pyx"))]
    #[test_case(Rule::OsGetcwd, Path::new("PTH109.pyx"))]
    #[test_case(Rule::OsPathExists, Path::new("PTH110.pyx"))]
    #[test_case(Rule::OsPathExpanduser, Path::new("PTH111.pyx"))]
    #[test_case(Rule::OsPathIsdir, Path::new("PTH112.pyx"))]
    #[test_case(Rule::OsPathIsfile, Path::new("PTH113.pyx"))]
    #[test_case(Rule::OsPathIslink, Path::new("PTH114.pyx"))]
    #[test_case(Rule::OsReadlink, Path::new("PTH115.pyx"))]
    #[test_case(Rule::OsStat, Path::new("PTH116.pyx"))]
    #[test_case(Rule::OsPathIsabs, Path::new("PTH117.pyx"))]
    #[test_case(Rule::OsPathJoin, Path::new("PTH118.pyx"))]
    #[test_case(Rule::OsPathBasename, Path::new("PTH119.pyx"))]
    #[test_case(Rule::OsPathDirname, Path::new("PTH120.pyx"))]
    #[test_case(Rule::OsPathSamefile, Path::new("PTH121.pyx"))]
    #[test_case(Rule::OsPathSplitext, Path::new("PTH122.pyx"))]
    fn cython(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_cython__{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_use_pathlib/cython").join(path).as_path(),
            &settings::LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
