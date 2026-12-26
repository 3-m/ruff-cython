//! Rules from [flake8-import-conventions](https://github.com/joaopalmeiro/flake8-import-conventions).
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use rustc_hash::{FxHashMap, FxHashSet};
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::registry::Rule;
    use crate::rules::flake8_import_conventions::settings::{BannedAliases, default_aliases};
    use crate::settings::{LinterSettings, types::PreviewMode};
    use crate::test::test_path;

    #[test]
    fn defaults_exclude_preview_aliases() {
        let settings = LinterSettings::for_rule(Rule::UnconventionalImportAlias);
        let aliases = &settings.flake8_import_conventions.aliases;

        assert_eq!(aliases.get("numpy").map(String::as_str), Some("np"));
        assert!(!aliases.contains_key("plotly.graph_objects"));
        assert!(!aliases.contains_key("statsmodels.api"));
    }

    #[test_case(Rule::UnconventionalImportAlias, Path::new("ICN001.pyx"))]
    #[test_case(Rule::BannedImportAlias, Path::new("ICN002.pyx"))]
    #[test_case(Rule::BannedImportFrom, Path::new("ICN003.pyx"))]
    fn cython(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_cython__{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_import_conventions/cython")
                .join(path)
                .as_path(),
            &LinterSettings {
                flake8_import_conventions: super::settings::Settings {
                    aliases: default_aliases(PreviewMode::Disabled),
                    banned_aliases: FxHashMap::from_iter([
                        (
                            "typing".to_string(),
                            BannedAliases::from_iter(["t".to_string(), "ty".to_string()]),
                        ),
                        (
                            "numpy".to_string(),
                            BannedAliases::from_iter(["nmp".to_string(), "npy".to_string()]),
                        ),
                    ]),
                    banned_from: FxHashSet::from_iter([
                        "typing".to_string(),
                        "pandas".to_string(),
                        "numpy".to_string(),
                    ]),
                },
                ..LinterSettings::for_rule(rule_code)
            },
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }
}
