/// A list of all builtins that are available in IPython.
///
/// How to create this list:
/// ```python
/// import json
/// from subprocess import check_output
///
/// builtins_python = json.loads(check_output(["python3", "-c" "import json; print(json.dumps(dir(__builtins__)))"]))
/// builtins_ipython = json.loads(check_output(["ipython3", "-c" "import json; print(json.dumps(dir(__builtins__)))"]))
/// print(sorted(set(builtins_ipython) - set(builtins_python)))
/// ```
///
/// Intended to be kept in sync with [`is_ipython_builtin`].
const IPYTHON_BUILTINS: &[&str] = &["__IPYTHON__", "display", "get_ipython"];

/// Globally defined names which are not attributes of the builtins module, or
/// are only present on some platforms.
const MAGIC_GLOBALS: &[&str] = &[
    "WindowsError",
    "__annotations__",
    "__builtins__",
    "__warningregistry__",
    "__file__",
];

/// Magic globals that were removed in Python 3.15.
const PRE_PY315_MAGIC_GLOBALS: &[&str] = &["__cached__"];

/// Magic globals that are only available starting in specific Python versions.
///
/// `__annotate__` was introduced in Python 3.14.
static PY314_PLUS_MAGIC_GLOBALS: &[&str] = &["__annotate__"];

static ALWAYS_AVAILABLE_BUILTINS: &[&str] = &[
    "ArithmeticError",
    "AssertionError",
    "AttributeError",
    "BaseException",
    "BlockingIOError",
    "BrokenPipeError",
    "BufferError",
    "BytesWarning",
    "ChildProcessError",
    "ConnectionAbortedError",
    "ConnectionError",
    "ConnectionRefusedError",
    "ConnectionResetError",
    "DeprecationWarning",
    "EOFError",
    "Ellipsis",
    "EnvironmentError",
    "Exception",
    "False",
    "FileExistsError",
    "FileNotFoundError",
    "FloatingPointError",
    "FutureWarning",
    "GeneratorExit",
    "IOError",
    "ImportError",
    "ImportWarning",
    "IndentationError",
    "IndexError",
    "InterruptedError",
    "IsADirectoryError",
    "KeyError",
    "KeyboardInterrupt",
    "LookupError",
    "MemoryError",
    "ModuleNotFoundError",
    "NameError",
    "None",
    "NotADirectoryError",
    "NotImplemented",
    "NotImplementedError",
    "OSError",
    "OverflowError",
    "PendingDeprecationWarning",
    "PermissionError",
    "ProcessLookupError",
    "RecursionError",
    "ReferenceError",
    "ResourceWarning",
    "RuntimeError",
    "RuntimeWarning",
    "StopAsyncIteration",
    "StopIteration",
    "SyntaxError",
    "SyntaxWarning",
    "SystemError",
    "SystemExit",
    "TabError",
    "TimeoutError",
    "True",
    "TypeError",
    "UnboundLocalError",
    "UnicodeDecodeError",
    "UnicodeEncodeError",
    "UnicodeError",
    "UnicodeTranslateError",
    "UnicodeWarning",
    "UserWarning",
    "ValueError",
    "Warning",
    "ZeroDivisionError",
    "__build_class__",
    "__debug__",
    "__doc__",
    "__import__",
    "__loader__",
    "__name__",
    "__package__",
    "__spec__",
    "abs",
    "all",
    "any",
    "ascii",
    "bin",
    "bool",
    "breakpoint",
    "bytearray",
    "bytes",
    "callable",
    "chr",
    "classmethod",
    "compile",
    "complex",
    "copyright",
    "credits",
    "delattr",
    "dict",
    "dir",
    "divmod",
    "enumerate",
    "eval",
    "exec",
    "exit",
    "filter",
    "float",
    "format",
    "frozenset",
    "getattr",
    "globals",
    "hasattr",
    "hash",
    "help",
    "hex",
    "id",
    "input",
    "int",
    "isinstance",
    "issubclass",
    "iter",
    "len",
    "license",
    "list",
    "locals",
    "map",
    "max",
    "memoryview",
    "min",
    "next",
    "object",
    "oct",
    "open",
    "ord",
    "pow",
    "print",
    "property",
    "quit",
    "range",
    "repr",
    "reversed",
    "round",
    "set",
    "setattr",
    "slice",
    "sorted",
    "staticmethod",
    "str",
    "sum",
    "super",
    "tuple",
    "type",
    "vars",
    "zip",
];
static PY310_PLUS_BUILTINS: &[&str] = &["EncodingWarning", "aiter", "anext"];
static PY311_PLUS_BUILTINS: &[&str] = &["BaseExceptionGroup", "ExceptionGroup"];
static PY313_PLUS_BUILTINS: &[&str] = &["PythonFinalizationError"];
static PY315_PLUS_BUILTINS: &[&str] = &[
    "frozendict",
    "sentinel",
    "__lazy_import__",
    "ImportCycleError",
];

/// Return the list of builtins for the given Python minor version.
///
/// Intended to be kept in sync with [`is_python_builtin`].
pub fn python_builtins(minor_version: u8, is_notebook: bool) -> impl Iterator<Item = &'static str> {
    let py310_builtins = if minor_version >= 10 {
        Some(PY310_PLUS_BUILTINS)
    } else {
        None
    };
    let py311_builtins = if minor_version >= 11 {
        Some(PY311_PLUS_BUILTINS)
    } else {
        None
    };
    let py313_builtins = if minor_version >= 13 {
        Some(PY313_PLUS_BUILTINS)
    } else {
        None
    };
    let py315_builtins = if minor_version >= 15 {
        Some(PY315_PLUS_BUILTINS)
    } else {
        None
    };
    let ipython_builtins = if is_notebook {
        Some(IPYTHON_BUILTINS)
    } else {
        None
    };

    py310_builtins
        .into_iter()
        .chain(py311_builtins)
        .chain(py313_builtins)
        .chain(py315_builtins)
        .chain(ipython_builtins)
        .flatten()
        .chain(ALWAYS_AVAILABLE_BUILTINS)
        .copied()
}

/// Return the list of magic globals for the given Python minor version.
pub fn python_magic_globals(minor_version: u8) -> impl Iterator<Item = &'static str> {
    let py314_magic_globals = if minor_version >= 14 {
        Some(PY314_PLUS_MAGIC_GLOBALS)
    } else {
        None
    };

    let pre_py315_magic_globals = if minor_version < 15 {
        Some(PRE_PY315_MAGIC_GLOBALS)
    } else {
        None
    };

    py314_magic_globals
        .into_iter()
        .chain(pre_py315_magic_globals)
        .flatten()
        .chain(MAGIC_GLOBALS)
        .copied()
}

/// Returns `true` if the given name is that of a Python builtin.
///
/// Intended to be kept in sync with [`python_builtins`].
pub fn is_python_builtin(name: &str, minor_version: u8, is_notebook: bool) -> bool {
    if is_notebook && is_ipython_builtin(name) {
        return true;
    }
    matches!(
        (minor_version, name),
        (
            _,
            "ArithmeticError"
                | "AssertionError"
                | "AttributeError"
                | "BaseException"
                | "BlockingIOError"
                | "BrokenPipeError"
                | "BufferError"
                | "BytesWarning"
                | "ChildProcessError"
                | "ConnectionAbortedError"
                | "ConnectionError"
                | "ConnectionRefusedError"
                | "ConnectionResetError"
                | "DeprecationWarning"
                | "EOFError"
                | "Ellipsis"
                | "EnvironmentError"
                | "Exception"
                | "False"
                | "FileExistsError"
                | "FileNotFoundError"
                | "FloatingPointError"
                | "FutureWarning"
                | "GeneratorExit"
                | "IOError"
                | "ImportError"
                | "ImportWarning"
                | "IndentationError"
                | "IndexError"
                | "InterruptedError"
                | "IsADirectoryError"
                | "KeyError"
                | "KeyboardInterrupt"
                | "LookupError"
                | "MemoryError"
                | "ModuleNotFoundError"
                | "NameError"
                | "None"
                | "NotADirectoryError"
                | "NotImplemented"
                | "NotImplementedError"
                | "OSError"
                | "OverflowError"
                | "PendingDeprecationWarning"
                | "PermissionError"
                | "ProcessLookupError"
                | "RecursionError"
                | "ReferenceError"
                | "ResourceWarning"
                | "RuntimeError"
                | "RuntimeWarning"
                | "StopAsyncIteration"
                | "StopIteration"
                | "SyntaxError"
                | "SyntaxWarning"
                | "SystemError"
                | "SystemExit"
                | "TabError"
                | "TimeoutError"
                | "True"
                | "TypeError"
                | "UnboundLocalError"
                | "UnicodeDecodeError"
                | "UnicodeEncodeError"
                | "UnicodeError"
                | "UnicodeTranslateError"
                | "UnicodeWarning"
                | "UserWarning"
                | "ValueError"
                | "Warning"
                | "ZeroDivisionError"
                | "__build_class__"
                | "__debug__"
                | "__doc__"
                | "__import__"
                | "__loader__"
                | "__name__"
                | "__package__"
                | "__spec__"
                | "abs"
                | "all"
                | "any"
                | "ascii"
                | "bin"
                | "bool"
                | "breakpoint"
                | "bytearray"
                | "bytes"
                | "callable"
                | "chr"
                | "classmethod"
                | "compile"
                | "complex"
                | "copyright"
                | "credits"
                | "delattr"
                | "dict"
                | "dir"
                | "divmod"
                | "enumerate"
                | "eval"
                | "exec"
                | "exit"
                | "filter"
                | "float"
                | "format"
                | "frozenset"
                | "getattr"
                | "globals"
                | "hasattr"
                | "hash"
                | "help"
                | "hex"
                | "id"
                | "input"
                | "int"
                | "isinstance"
                | "issubclass"
                | "iter"
                | "len"
                | "license"
                | "list"
                | "locals"
                | "map"
                | "max"
                | "memoryview"
                | "min"
                | "next"
                | "object"
                | "oct"
                | "open"
                | "ord"
                | "pow"
                | "print"
                | "property"
                | "quit"
                | "range"
                | "repr"
                | "reversed"
                | "round"
                | "set"
                | "setattr"
                | "slice"
                | "sorted"
                | "staticmethod"
                | "str"
                | "sum"
                | "super"
                | "tuple"
                | "type"
                | "vars"
                | "zip"
        ) | (10.., "EncodingWarning" | "aiter" | "anext")
            | (11.., "BaseExceptionGroup" | "ExceptionGroup")
            | (13.., "PythonFinalizationError")
            | (
                15..,
                "frozendict" | "sentinel" | "__lazy_import__" | "ImportCycleError"
            )
    )
}

/// Return `Some(version)`, where `version` corresponds to the Python minor version
/// in which the builtin was added
pub fn version_builtin_was_added(name: &str) -> Option<u8> {
    if PY310_PLUS_BUILTINS.contains(&name) {
        Some(10)
    } else if PY311_PLUS_BUILTINS.contains(&name) {
        Some(11)
    } else if PY313_PLUS_BUILTINS.contains(&name) {
        Some(13)
    } else if PY315_PLUS_BUILTINS.contains(&name) {
        Some(15)
    } else if ALWAYS_AVAILABLE_BUILTINS.contains(&name) {
        Some(0)
    } else {
        None
    }
}

/// Returns `true` if the given name is that of a Python builtin iterator.
pub fn is_iterator(name: &str) -> bool {
    matches!(
        name,
        "enumerate" | "filter" | "map" | "reversed" | "zip" | "iter"
    )
}

/// Returns `true` if the given name is that of an IPython builtin.
///
/// Intended to be kept in sync with [`IPYTHON_BUILTINS`].
fn is_ipython_builtin(name: &str) -> bool {
    // Constructed by converting the `IPYTHON_BUILTINS` slice to a `match` expression.
    matches!(name, "__IPYTHON__" | "display" | "get_ipython")
}

/// Returns `true` if the given name is that of a builtin exception.
///
/// See: <https://docs.python.org/3/library/exceptions.html#exception-hierarchy>
pub fn is_exception(name: &str, minor_version: u8) -> bool {
    matches!(
        (minor_version, name),
        (
            _,
            "BaseException"
                | "GeneratorExit"
                | "KeyboardInterrupt"
                | "SystemExit"
                | "Exception"
                | "ArithmeticError"
                | "FloatingPointError"
                | "OverflowError"
                | "ZeroDivisionError"
                | "AssertionError"
                | "AttributeError"
                | "BufferError"
                | "EOFError"
                | "ImportError"
                | "ModuleNotFoundError"
                | "LookupError"
                | "IndexError"
                | "KeyError"
                | "MemoryError"
                | "NameError"
                | "UnboundLocalError"
                | "OSError"
                | "BlockingIOError"
                | "ChildProcessError"
                | "ConnectionError"
                | "BrokenPipeError"
                | "ConnectionAbortedError"
                | "ConnectionRefusedError"
                | "ConnectionResetError"
                | "FileExistsError"
                | "FileNotFoundError"
                | "InterruptedError"
                | "IsADirectoryError"
                | "NotADirectoryError"
                | "PermissionError"
                | "ProcessLookupError"
                | "TimeoutError"
                | "ReferenceError"
                | "RuntimeError"
                | "NotImplementedError"
                | "RecursionError"
                | "StopAsyncIteration"
                | "StopIteration"
                | "SyntaxError"
                | "IndentationError"
                | "TabError"
                | "SystemError"
                | "TypeError"
                | "ValueError"
                | "UnicodeError"
                | "UnicodeDecodeError"
                | "UnicodeEncodeError"
                | "UnicodeTranslateError"
                | "Warning"
                | "BytesWarning"
                | "DeprecationWarning"
                | "FutureWarning"
                | "ImportWarning"
                | "PendingDeprecationWarning"
                | "ResourceWarning"
                | "RuntimeWarning"
                | "SyntaxWarning"
                | "UnicodeWarning"
                | "UserWarning"
        ) | (10.., "EncodingWarning")
            | (11.., "BaseExceptionGroup" | "ExceptionGroup")
            | (13.., "PythonFinalizationError")
            | (15.., "ImportCycleError")
    )
}

/// C type keywords Cython accepts as base types, from `modifiers_and_name_to_type` in
/// `Cython/Compiler/PyrexTypes.py`.
const BASIC_C_TYPE_NAMES: &[&str] = &[
    "bint", "char", "complex", "double", "float", "int", "long", "short", "signed", "unsigned",
    "void",
];

/// Typedefs Cython provides without a `cimport`, from `fixed_sign_int_types` and
/// `modifiers_and_name_to_type` in `Cython/Compiler/PyrexTypes.py`.
const SPECIAL_BASIC_C_TYPE_NAMES: &[&str] = &[
    "Py_UCS4",
    "Py_UNICODE",
    "Py_hash_t",
    "Py_ssize_t",
    "Py_tss_t",
    "ptrdiff_t",
    "size_t",
    "ssize_t",
];

/// C structs in Cython's builtin scope, from `builtin_structs_table` in
/// `Cython/Compiler/Builtin.py`.
const BUILTIN_STRUCT_NAMES: &[&str] = &["Py_buffer", "Py_complex"];

/// Python types Cython declares at every target version, from `builtin_types_table` in
/// `Cython/Compiler/Builtin.py`.
const EXTRA_BUILTIN_TYPE_NAMES: &[&str] = &["frozendict"];

/// Python 2 names that Cython still resolves at `language_level=3`, from `BuiltinScope.lookup` in
/// `Cython/Compiler/Symtab.py` and `builtin_function_table` in `Cython/Compiler/Builtin.py`.
///
/// `long` is omitted because Cython only resolves it at `language_level=2`. It is still accepted as
/// a C type keyword via [`BASIC_C_TYPE_NAMES`].
const LEGACY_BUILTIN_NAMES: &[&str] = &[
    "basestring",
    "getattr3",
    "intern",
    "reload",
    "unichr",
    "unicode",
    "xrange",
];

/// Packages of declarations bundled with Cython, which a `cimport` resolves against
/// `Cython/Includes/` rather than the Python import path.
const CIMPORT_ROOTS: &[&str] = &["cpython", "cython", "libc", "libcpp", "numpy", "posix"];

/// Returns `true` if `name` resolves in a Cython source without a declaration.
///
/// `NULL` and `sizeof` are absent because Cython's parser handles them, and `address`, `typeof`
/// and the `cython` pseudo-module need an explicit `cimport cython` or semantic companion binding.
pub fn is_cython_builtin(name: &str) -> bool {
    BASIC_C_TYPE_NAMES.contains(&name)
        || SPECIAL_BASIC_C_TYPE_NAMES.contains(&name)
        || BUILTIN_STRUCT_NAMES.contains(&name)
        || EXTRA_BUILTIN_TYPE_NAMES.contains(&name)
        || LEGACY_BUILTIN_NAMES.contains(&name)
}

/// Returns `true` if `name` is a C type Cython provides without a declaration.
///
/// This intentionally excludes Python types and builtin functions that
/// [`is_cython_builtin`] also recognizes.
pub fn is_cython_c_type(name: &str) -> bool {
    BASIC_C_TYPE_NAMES.contains(&name)
        || SPECIAL_BASIC_C_TYPE_NAMES.contains(&name)
        || BUILTIN_STRUCT_NAMES.contains(&name)
}

/// Returns `true` if `name` is the root of a package of declarations bundled with Cython.
pub fn is_cython_cimport_root(name: &str) -> bool {
    CIMPORT_ROOTS.contains(&name)
}

#[cfg(test)]
mod tests {
    use super::{is_cython_builtin, is_cython_cimport_root};

    #[test]
    fn c_type_names_are_builtins() {
        assert!(is_cython_builtin("int"));
        assert!(is_cython_builtin("bint"));
        assert!(is_cython_builtin("Py_ssize_t"));
        assert!(is_cython_builtin("size_t"));
        assert!(is_cython_builtin("unsigned"));
        assert!(is_cython_builtin("void"));
    }

    #[test]
    fn parser_level_constructs_are_not_builtins() {
        assert!(!is_cython_builtin("NULL"));
        assert!(!is_cython_builtin("sizeof"));
        assert!(!is_cython_builtin("cython"));
        assert!(!is_cython_builtin("address"));
        assert!(!is_cython_builtin("typeof"));
    }

    #[test]
    fn legacy_python_2_names_resolve_at_language_level_3() {
        assert!(is_cython_builtin("unicode"));
        assert!(is_cython_builtin("basestring"));
        assert!(is_cython_builtin("unichr"));
        assert!(is_cython_builtin("xrange"));
        assert!(is_cython_builtin("getattr3"));
        assert!(is_cython_builtin("intern"));
        assert!(is_cython_builtin("reload"));
    }

    #[test]
    fn builtin_structs_need_no_cimport() {
        assert!(is_cython_builtin("Py_buffer"));
        assert!(is_cython_builtin("Py_complex"));
        assert!(is_cython_builtin("frozendict"));
    }

    #[test]
    fn cimport_roots_are_recognized() {
        assert!(is_cython_cimport_root("libc"));
        assert!(is_cython_cimport_root("libcpp"));
        assert!(is_cython_cimport_root("cpython"));
        assert!(is_cython_cimport_root("posix"));
        assert!(is_cython_cimport_root("numpy"));
        assert!(is_cython_cimport_root("cython"));
        assert!(!is_cython_cimport_root("collections"));
    }
}
