//! Rules from [flake8-async](https://pypi.org/project/flake8-async/).
mod helpers;
pub(crate) mod rules;

#[cfg(test)]
mod tests {
    use std::path::Path;

    use anyhow::Result;
    use test_case::test_case;

    use crate::assert_diagnostics;
    use crate::registry::Rule;
    use crate::settings::LinterSettings;
    use crate::test::test_path;
    use ruff_python_ast::PythonVersion;

    #[test_case(Rule::AsyncFunctionWithTimeout, Path::new("ASYNC109_0.py"))]
    #[test_case(Rule::AsyncFunctionWithTimeout, Path::new("ASYNC109_1.py"))]
    #[test_case(Rule::CancelScopeNoCheckpoint, Path::new("cython/ASYNC100.pyx"))]
    #[test_case(Rule::TrioCallNotAwaited, Path::new("cython/ASYNC105.pyx"))]
    #[test_case(Rule::AsyncZeroSleep, Path::new("cython/ASYNC115.pyx"))]
    #[test_case(Rule::LongSleepNotForever, Path::new("cython/ASYNC116.pyx"))]
    #[test_case(
        Rule::BlockingHttpCallInAsyncFunction,
        Path::new("cython/ASYNC210.pyx")
    )]
    #[test_case(
        Rule::BlockingHttpCallHttpxInAsyncFunction,
        Path::new("cython/ASYNC212.pyx")
    )]
    #[test_case(
        Rule::CreateSubprocessInAsyncFunction,
        Path::new("cython/ASYNC220.pyx")
    )]
    #[test_case(Rule::RunProcessInAsyncFunction, Path::new("cython/ASYNC221.pyx"))]
    #[test_case(Rule::WaitForProcessInAsyncFunction, Path::new("cython/ASYNC222.pyx"))]
    #[test_case(
        Rule::BlockingOpenCallInAsyncFunction,
        Path::new("cython/ASYNC230.pyx")
    )]
    #[test_case(
        Rule::BlockingPathCallInAsyncFunction,
        Path::new("cython/ASYNC240.pyx")
    )]
    #[test_case(Rule::BlockingInputInAsyncFunction, Path::new("cython/ASYNC250.pyx"))]
    #[test_case(Rule::BlockingSleepInAsyncFunction, Path::new("cython/ASYNC251.pyx"))]
    #[test_case(Rule::AsyncFunctionWithTimeout, Path::new("cython/ASYNC109.pyx"))]
    #[test_case(
        Rule::YieldInContextManagerInAsyncGenerator,
        Path::new("cython/ASYNC119.pyx")
    )]
    #[test_case(Rule::AsyncBusyWait, Path::new("cython/ASYNC110.pyx"))]
    fn rules(rule_code: Rule, path: &Path) -> Result<()> {
        let snapshot = format!("{}_{}", rule_code.name(), path.to_string_lossy());
        let diagnostics = test_path(
            Path::new("flake8_async").join(path).as_path(),
            &LinterSettings::for_rule(rule_code),
        )?;
        assert_diagnostics!(snapshot, diagnostics);
        Ok(())
    }

    #[test_case(Path::new("ASYNC109_0.py"); "asyncio")]
    #[test_case(Path::new("ASYNC109_1.py"); "trio")]
    fn async109_python_310_or_older(path: &Path) -> Result<()> {
        let diagnostics = test_path(
            Path::new("flake8_async").join(path),
            &LinterSettings::for_rule(Rule::AsyncFunctionWithTimeout)
                .with_target_version(PythonVersion::PY310),
        )?;
        assert_diagnostics!(path.file_name().unwrap().to_str().unwrap(), diagnostics);
        Ok(())
    }
}
