//! Rules from [flake8-bandit](https://pypi.org/project/flake8-bandit/).
mod helpers;
pub(crate) mod rules;
pub mod settings;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::registry::Rule;
    use crate::settings::LinterSettings;
    use crate::test::test_path;
    use crate::{assert_diagnostics, assert_diagnostics_diff};

    #[test_case(Rule::HardcodedTempFile, Path::new("S108.py"))]
    #[test_case(Rule::SuspiciousMarkSafeUsage, Path::new("S308.py"))]
    #[test_case(Rule::SuspiciousLxmlImport, Path::new("S410.py"))]
    #[test_case(Rule::SuspiciousLxmlImport, Path::new("S410.pyi"))]
    #[test_case(Rule::TryExceptPass, Path::new("S110.py"))]
    #[test_case(Rule::Exec, Path::new("cython/S102.pyx"))]
    #[test_case(Rule::TryExceptContinue, Path::new("cython/S112.pyx"))]
    #[test_case(Rule::TryExceptPass, Path::new("cython/S110.pyx"))]
    #[test_case(Rule::Assert, Path::new("cython/S101.pyx"))]
    #[test_case(Rule::BadFilePermissions, Path::new("cython/S103.pyx"))]
    #[test_case(Rule::HardcodedBindAllInterfaces, Path::new("cython/S104.pyx"))]
    #[test_case(Rule::HardcodedPasswordString, Path::new("cython/S105.pyx"))]
    #[test_case(Rule::HardcodedPasswordArgument, Path::new("cython/S106.pyx"))]
    #[test_case(Rule::HardcodedPasswordParameterDefault, Path::new("cython/S107.pyx"))]
    #[test_case(Rule::HardcodedTempFile, Path::new("cython/S108.pyx"))]
    #[test_case(Rule::RequestWithoutTimeout, Path::new("cython/S113.pyx"))]
    #[test_case(Rule::FlaskDebugTrue, Path::new("cython/S201.pyx"))]
    #[test_case(Rule::TarfileUnsafeMembers, Path::new("cython/S202.pyx"))]
    #[test_case(Rule::SuspiciousPickleUsage, Path::new("cython/S301.pyx"))]
    #[test_case(Rule::SuspiciousMarshalUsage, Path::new("cython/S302.pyx"))]
    #[test_case(Rule::SuspiciousInsecureHashUsage, Path::new("cython/S303.pyx"))]
    #[test_case(Rule::SuspiciousInsecureCipherUsage, Path::new("cython/S304.pyx"))]
    #[test_case(Rule::SuspiciousInsecureCipherModeUsage, Path::new("cython/S305.pyx"))]
    #[test_case(Rule::SuspiciousMktempUsage, Path::new("cython/S306.pyx"))]
    #[test_case(Rule::Eval, Path::new("cython/S307.pyx"))]
    #[test_case(Rule::SuspiciousMarkSafeUsage, Path::new("cython/S308.pyx"))]
    #[test_case(Rule::SuspiciousURLOpenUsage, Path::new("cython/S310.pyx"))]
    #[test_case(
        Rule::SuspiciousNonCryptographicRandomUsage,
        Path::new("cython/S311.pyx")
    )]
    #[test_case(Rule::SuspiciousTelnetlibUsage, Path::new("cython/S312.pyx"))]
    #[test_case(Rule::SuspiciousXMLCElementTreeUsage, Path::new("cython/S313.pyx"))]
    #[test_case(Rule::SuspiciousXMLElementTreeUsage, Path::new("cython/S314.pyx"))]
    #[test_case(Rule::SuspiciousXMLExpatReaderUsage, Path::new("cython/S315.pyx"))]
    #[test_case(Rule::SuspiciousXMLExpatBuilderUsage, Path::new("cython/S316.pyx"))]
    #[test_case(Rule::SuspiciousXMLSaxUsage, Path::new("cython/S317.pyx"))]
    #[test_case(Rule::SuspiciousXMLMiniDOMUsage, Path::new("cython/S318.pyx"))]
    #[test_case(Rule::SuspiciousXMLPullDOMUsage, Path::new("cython/S319.pyx"))]
    #[test_case(Rule::SuspiciousXMLETreeUsage, Path::new("cython/S320.pyx"))]
    #[test_case(Rule::SuspiciousFtplibUsage, Path::new("cython/S321.pyx"))]
    #[test_case(Rule::SuspiciousUnverifiedContextUsage, Path::new("cython/S323.pyx"))]
    #[test_case(Rule::HashlibInsecureHashFunction, Path::new("cython/S324.pyx"))]
    #[test_case(Rule::SuspiciousTelnetlibImport, Path::new("cython/S401.pyx"))]
    #[test_case(Rule::SuspiciousFtplibImport, Path::new("cython/S402.pyx"))]
    #[test_case(Rule::SuspiciousPickleImport, Path::new("cython/S403.pyx"))]
    #[test_case(Rule::SuspiciousSubprocessImport, Path::new("cython/S404.pyx"))]
    #[test_case(Rule::SuspiciousXmlEtreeImport, Path::new("cython/S405.pyx"))]
    #[test_case(Rule::SuspiciousXmlSaxImport, Path::new("cython/S406.pyx"))]
    #[test_case(Rule::SuspiciousXmlExpatImport, Path::new("cython/S407.pyx"))]
    #[test_case(Rule::SuspiciousXmlMinidomImport, Path::new("cython/S408.pyx"))]
    #[test_case(Rule::SuspiciousXmlPulldomImport, Path::new("cython/S409.pyx"))]
    #[test_case(Rule::SuspiciousLxmlImport, Path::new("cython/S410.pyx"))]
    #[test_case(Rule::SuspiciousXmlrpcImport, Path::new("cython/S411.pyx"))]
    #[test_case(Rule::SuspiciousHttpoxyImport, Path::new("cython/S412.pyx"))]
    #[test_case(Rule::SuspiciousPycryptoImport, Path::new("cython/S413.pyx"))]
    #[test_case(Rule::SuspiciousPyghmiImport, Path::new("cython/S415.pyx"))]
    #[test_case(Rule::RequestWithNoCertValidation, Path::new("cython/S501.pyx"))]
    #[test_case(Rule::SslInsecureVersion, Path::new("cython/S502.pyx"))]
    #[test_case(Rule::SslWithBadDefaults, Path::new("cython/S503.pyx"))]
    #[test_case(Rule::SslWithNoVersion, Path::new("cython/S504.pyx"))]
    #[test_case(Rule::WeakCryptographicKey, Path::new("cython/S505.pyx"))]
    #[test_case(Rule::UnsafeYAMLLoad, Path::new("cython/S506.pyx"))]
    #[test_case(Rule::SSHNoHostKeyVerification, Path::new("cython/S507.pyx"))]
    #[test_case(Rule::SnmpInsecureVersion, Path::new("cython/S508.pyx"))]
    #[test_case(Rule::SnmpWeakCryptography, Path::new("cython/S509.pyx"))]
    #[test_case(Rule::ParamikoCall, Path::new("cython/S601.pyx"))]
    #[test_case(Rule::SubprocessPopenWithShellEqualsTrue, Path::new("cython/S602.pyx"))]
    #[test_case(Rule::SubprocessWithoutShellEqualsTrue, Path::new("cython/S603.pyx"))]
    #[test_case(Rule::CallWithShellEqualsTrue, Path::new("cython/S604.pyx"))]
    #[test_case(Rule::StartProcessWithAShell, Path::new("cython/S605.pyx"))]
    #[test_case(Rule::StartProcessWithNoShell, Path::new("cython/S606.pyx"))]
    #[test_case(Rule::StartProcessWithPartialPath, Path::new("cython/S607.pyx"))]
    #[test_case(Rule::SuspiciousSqlStringConstruction, Path::new("cython/S608.pyx"))]
    #[test_case(Rule::UnixCommandWildcardInjection, Path::new("cython/S609.pyx"))]
    #[test_case(Rule::DjangoExtra, Path::new("cython/S610.pyx"))]
    #[test_case(Rule::DjangoRawSql, Path::new("cython/S611.pyx"))]
    #[test_case(Rule::LoggingConfigInsecureListen, Path::new("cython/S612.pyx"))]
    #[test_case(Rule::Jinja2AutoescapeFalse, Path::new("cython/S701.pyx"))]
    #[test_case(Rule::MakoTemplates, Path::new("cython/S702.pyx"))]
    #[test_case(Rule::UnsafeMarkupUse, Path::new("cython/S704.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_bandit").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Rule::SuspiciousMarkSafeUsage, Path::new("S308.py"))]
    fn preview_rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("preview__{}_{}", rule_code.name(), path.to_string_lossy());

        assert_diagnostics_diff!(
            snapshot,
            Path::new("flake8_bandit").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
            &LinterSettings::for_rule(rule_code).with_preview_mode()
        );
        Ok(())
    }

    #[test]
    fn check_hardcoded_tmp_additional_dirs() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_bandit/S108.py"),
            &LinterSettings {
                flake8_bandit: super::settings::Settings {
                    hardcoded_tmp_directory: vec![
                        "/tmp".to_string(),
                        "/var/tmp".to_string(),
                        "/dev/shm".to_string(),
                        "/foo".to_string(),
                    ],
                    ..Default::default()
                },
                ..LinterSettings::for_rule(Rule::HardcodedTempFile)
            },
        )?;
        assert_diagnostics!("S108_extend", diagnostics);
        Ok(())
    }

    #[test]
    fn check_typed_exception() -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_bandit/S110.py"),
            &LinterSettings {
                flake8_bandit: super::settings::Settings {
                    check_typed_exception: true,
                    ..Default::default()
                },
                ..LinterSettings::for_rule(Rule::TryExceptPass)
            },
        )?;
        assert_diagnostics!("S110_typed", diagnostics);
        Ok(())
    }
}
