# Cython support

Ruff provides experimental support for linting and formatting Cython source files. The support is
available in [preview](preview.md) and targets Cython 3 source using Python 3 syntax.

Ruff recognizes the standard Cython file extensions:

- `.pyx` implementation files
- `.pxd` declaration files
- `.pxi` include files

These extensions are included in directory discovery only when preview is enabled:

```console
ruff check --preview .
ruff format --preview .
```

Files passed explicitly are also treated as Cython only when preview is enabled for the tool that
processes them: `lint.preview` (or `--preview`) for `ruff check`, and `format.preview` (or
`--preview`) for `ruff format`. Without preview, `.pyx`, `.pxd` and `.pxi` files, and files mapped
to Cython, are parsed as ordinary Python, so Cython-only syntax is reported as a syntax error.

To treat another extension as Cython, use the [`extension`](settings.md#extension) setting
together with preview:

=== "pyproject.toml"

    ```toml
    [tool.ruff]
    extension = { pyrex = "cython" }

    [tool.ruff.lint]
    preview = true
    ```

=== "ruff.toml"

    ```toml
    extension = { pyrex = "cython" }

    [lint]
    preview = true
    ```

=== "CLI"

    ```console
    ruff check --preview --extension pyrex:cython src
    ```

## Supported syntax

Ruff supports Cython language levels `3` and `3str`. A leading compiler directive such as
`# cython: language_level=3str` is honored. Language level 2 and most Python-2-only syntax are not
supported because Ruff does not support Python 2. Python 2 `print` and `exec` statements are
reported as syntax errors, as in Cython 3, while `raise E, value` is kept as written, so the rest
of the file can still be linted and formatted. A function with a tuple parameter, such as
`def f((a, b))`, can be linted but stops the file from being formatted.

Like Cython, Ruff also accepts some legacy spellings:

- Backquotes such as `` `x` `` produce the representation of `x`. Ruff checks the expression
  inside the backquotes and preserves the delimiters when formatting. Unlike `repr(x)`, this
  syntax works even if `repr` has been redefined.
- A leading-zero integer such as `0123` is an octal literal.
- `except A, target:` and `except (A, B), t[0]:` are read as an exception type and a binding
  target. The target can be a name or any other assignment target, such as `self.error`, `t[0]`
  or `(a, b)`, and stays bound after the handler.

Ruff checks style and correctness and is not a Cython compiler, so it does not report every error
Cython would. It does reject some syntax Cython rejects, including `a && b` and `&&x`. The spaced form `a & &b`,
a bitwise AND of an address-of expression, is accepted. A docstring in the body of a `cdef struct`,
`cdef union` or `ctypedef struct` is also a syntax error.

The parser accepts Cython's broad Cython 3 grammar rather than defining a Ruff-specific subset or
style dialect. This includes C declarations, extension types, C and C++ declarations, compile-time
constructs, casts, memoryviews, `cimport`, and other Cython syntax.

Counted loops such as `for i from 0 <= i < n` are supported both as statements and in
comprehensions, such as `[i for i from 0 <= i < n]`. The two occurrences of the loop variable
must match, and both comparisons must point in the same direction. Ruff reports inconsistent
headers as syntax errors rather than changing their meaning during formatting.

A `.py` file mapped to Cython, for example with `extension = { py = "cython" }`, is read in
Cython's [pure Python mode](https://cython.readthedocs.io/en/latest/src/tutorial/pure.html). As in
Cython, C-level syntax such as `cdef`, `cimport`, casts, C integer suffixes and the `NULL`
literal is not available there, so a name like `NULL` or `sizeof` is an ordinary Python name. The
file's augmenting `.pxd`, if present, is read like a `.pyx` file's companion.

## Linting

Ruff applies its existing lint rules to Cython; there is no separate `CY` rule family. Each rule
declares whether it runs on `.pyx`, `.pxd`, or `.pxi` files. As a result, selecting a rule or
rule family does not necessarily mean that every selected rule runs on Cython. Some rules do not
run on Cython where their Python-oriented semantic prerequisites do not model the corresponding
Cython construct.

Import sorting supports ordinary `import` statements, `cimport` statements, and
`from ... cimport ...` statements. For example, to check and fix imports:

```console
ruff check --preview --select I --fix .
```

As in Python, the imports are followed by two blank lines when the next statement is a function or
class definition, including a `cdef` or `cpdef` function, a decorated function declaration and a
`cdef class`, and by one blank line otherwise. isort instead uses two blank lines before any
statement that starts with `cdef` or `cpdef`, such as `cdef int count = 0`. To always use two
blank lines after imports, set
[`lines-after-imports`](settings.md#lint_isort_lines-after-imports) to `2`.

When fixing imports, Ruff keeps leading Cython declarations before inserted imports. It also
preserves imports in an including file when they are referenced by code from an included companion
file, regardless of that file's Cython extension. It also preserves module-level imports in files
known to be included, even when no use is visible in the included file. Function-local unused-import
checks still apply.

Linting models Cython bindings and scopes, including declarations in a sibling `.pxd` file and
names and references from transitively included files. When the command-line checker lints a set of
discovered files together, it carries known declarations from their includers into included files, so
a `.pyx` fragment can resolve names supplied by its known includer. A file linted without a
discovered includer remains independent; genuine undefined-name diagnostics in standalone `.pyx`
files remain diagnostics. Editor analysis currently uses only open documents to establish includer
context, so unopened includers are not inferred. A missing include is treated conservatively because
its declarations and references are unknown. Names supplied by companions are not assumed to be
Python builtins, even when their names match. Rules that require a known builtin, such as replacing
`type(1)` with `int`, do not make that replacement when a companion may provide a different `type`.
In addition:

- An `except ... as e` name is visible to the operands of `typeof` and `sizeof`.
- `UNAME_SYSNAME`, `UNAME_NODENAME`, `UNAME_RELEASE`, `UNAME_VERSION` and `UNAME_MACHINE` are
  defined in `IF` and `ELIF` conditions and in `DEF` values.
- The statement `cython.declare(name=type)` binds each keyword name.

There are a few current limitations:

- Only rules whose results are reliable on Cython run on Cython files. Check the rule
  documentation to see which rules are enabled for Cython; each rule's page indicates its
  Cython support status.
- The Cython rule set includes collection-concatenation, first-element allocation,
  parenthesized-operator, pytest-pattern, unused-unpacked-variable, mutable-default,
  useless-expression, generator-simplification, relative-import, enumerate-index-lookup, and
  suppression-comment checks.
  It also includes the Bugbear checks B007, B008, B015, B020, and B023. B006 reports on Cython
  functions but does not offer its fix because moving a default into a function body can be
  invalid for C-typed parameters. B007 also reports without its rename fix because the loop
  variable can be a Cython C-level binding.
- Rule families that also run on Cython include most flake8-bandit (`S`) rules, the
  flake8-annotations rules for missing parameter and return annotations (`ANN001`–`ANN003`,
  `ANN201`–`ANN206`, `ANN401`), flake8-boolean-trap (`FBT`), the non-stub flake8-pyi (`PYI`)
  rules, and checks for module and package naming (`A005`, `INP001`, `N999`, `RUF067`).
  - A C-declared parameter or return type counts as an annotation, so `def f(int x)` and
    `cdef int f(int x)` are annotated. An untyped `cdef` or `cpdef` parameter is reported because
    it is an implicit Python object. Cython rejects `->` return annotations in `cdef` and `cpdef`
    signatures, so the `ANN` rules do not offer fixes for those functions; `def` functions keep
    their fixes.
  - `bint` parameters of `def`, `cdef`, and `cpdef` functions are boolean-typed parameters for
    `FBT001` and `FBT002`.
  - `__init__.pyx` and `__init__.pxd` count as package markers for `.pyx` files.
    `N999` also treats them as package markers for `.pyx` and `.pxd` files in a directory without an
    `__init__.py`, so it checks the name of a package that only Cython initializes.
  - `RUF012` also reports shared mutable class attributes in `cdef class` bodies, but not C
    attribute declarations.
  - [`getattr-with-constant`](rules/getattr-with-constant.md) (`B009`) and
    [`setattr-with-constant`](rules/setattr-with-constant.md) (`B010`) report without their
    fixes. On a variable typed as a `cdef class`, `getattr(o, "x")` and `setattr(o, "x", v)` use
    Python attribute lookup, whereas `o.x` reads or writes the C field directly, so the rewrite
    can change behavior. `PYI016` also reports without its fix.
  - [`string-literal-in-exception`](rules/string-literal-in-exception.md) (`EM101`),
    [`f-string-in-exception`](rules/f-string-in-exception.md) (`EM102`) and
    [`str-format-in-exception`](rules/str-format-in-exception.md) (`EM103`) report without their
    fixes in `nogil` code. Cython holds the GIL while it evaluates a `raise` statement, but not for
    the separate assignment of the message that the fix inserts. They also report without fixes
    in a file whose `include` cannot be read or that uses a wildcard `cimport`, because any name
    the fix could choose for the message might already be declared there.
    [`mutable-fromkeys-value`](rules/mutable-fromkeys-value.md) (`RUF024`) does the same in such
    files.
- Some rules adjust their behavior for Cython syntax:
  - [`unnecessary-comprehension-in-any-or-all`](rules/unnecessary-comprehension-in-any-or-all.md) (`C419`) is
    disabled in `cpdef` functions and `nogil` contexts because its rewrite can change Cython
    semantics. This includes functions decorated with `cython.ccall` and functions or methods
    whose companion declarations may give them a `cpdef` signature.
    [`unnecessary-map`](rules/unnecessary-map.md) (`C417`) suppresses only the
    generator-expression case in those contexts, and
    [`unnecessary-iterable-allocation-for-first-element`](rules/unnecessary-iterable-allocation-for-first-element.md)
    (`RUF015`) suppresses only nontrivial list-comprehension cases that would create a generator;
    safe eligible diagnostics remain available.
  - [`unnecessary-list-index-lookup`](rules/unnecessary-list-index-lookup.md) (`PLR1736`) does
    not report a loop whose value variable has a declared C type, because assigning the element to
    it coerces the value. [`unnecessary-dict-index-lookup`](rules/unnecessary-dict-index-lookup.md)
    (`PLR1733`) follows the same rule.
  - [`non-augmented-assignment`](rules/non-augmented-assignment.md) (`PLR6104`) does not report
    assignments inside a `prange` loop. There, `x += 1` makes `x` a reduction shared across
    threads, while `x = x + 1` keeps it private to each thread.
  - [`bad-dunder-method-name`](rules/bad-dunder-method-name.md) (`PLW3201`) allows `__cinit__`,
    `__dealloc__`, `__getbuffer__`, `__releasebuffer__` and `__richcmp__` in a `cdef class`.
  - [`boolean-positional-value-in-call`](rules/boolean-positional-value-in-call.md) (`FBT003`)
    ignores calls on the `cython` module, such as the directive `@cython.boundscheck(False)`.
  - [`dunder-function-name`](rules/dunder-function-name.md) (`N807`) skips methods in a legacy
    `property` block and in a `cdef cppclass` body.
  - [`missing-whitespace`](rules/missing-whitespace.md) (`E231`) does not ask for a space after the
    `:` in memoryview and slice syntax, such as `double[:, ::1]`, on `cdef`, `cpdef` and
    `ctypedef` lines.
- The flake8-pyi rules that only run on `.pyi` stub files do not run on Cython files, because
  Cython files are not stubs.
- [`forward-annotation-syntax-error`](rules/forward-annotation-syntax-error.md) (`F722`) does not
  run on Cython, because a string annotation can hold a C type such as `"int*"`, which is not a
  Python expression.
- The TID251 banned-API and TID253 banned-module-level-import checks apply to ordinary Python
  `import` statements in Cython files. Cython `cimport` statements have separate semantics and
  are not treated as Python imports. The TID254 and TID255 lazy-import checks remain disabled
  because Python's `lazy import` syntax and `__lazy_modules__` mechanism are not Cython features.
- The pydoclint rules (`DOC`) check the docstrings of Python `def` functions, including `def`
  methods of a `cdef class`, but not yet the docstrings of `cdef` or `cpdef` functions.
- In `except ValueError, error:`, a plain name target such as `error` is the handler's name.
  Any other target, as in `except ValueError, self.error:`, is linted as the target of an
  assignment, so the handler has no name and rules that inspect the handler's name do not apply.
- Ruff uses its standard `# noqa` comments to suppress diagnostics in Cython files. Comments
  specific to other Cython linting tools are not recognized and need to be migrated to `# noqa`.
- A function parameter or local variable that shadows a module-level import is reported by
  [`redefined-outer-name`](rules/redefined-outer-name.md) (`PLW0621`), which is in preview.
- A Cython wildcard import is checked against the names declared by Cython's bundled `Includes`
  modules when deciding whether it can shadow a Python builtin. Builtins remain available after a
  wildcard import from an unknown project module; Ruff cannot inspect that module without loading
  its companion declaration file, so this follows Python's ordinary `import *` behavior. The
  bundled-module check includes names re-exported through transitive `from ... cimport *`
  declarations. The `cython` pseudo-module is resolved separately as an explicit or implicit
  Cython binding and is not treated as a builtin collision.
- E712 keeps its diagnostic for Python objects and `bint` values. It skips comparisons for
  non-boolean C values when their declaration is available; an attribute whose declaration
  cannot be determined is treated conservatively as a Python value. Return types of C functions
  imported with `cimport` are not currently exposed through the semantic binding, so those calls
  also retain E712.
- Ruff does not implement the legacy continuation-indentation diagnostics E122, E124, E125, E127,
  E128, E129, and E131. Use `ruff format` to normalize continuation indentation instead.

### Upstream syntax limitations

Several lint rules cannot currently provide their normal behavior for Cython because the
replacement or input syntax depends on language support that Cython does not yet provide:

- [`non-pep695-type-alias` (UP040)][UP040], [`non-pep695-generic-class` (UP046)][UP046], and
  [`non-pep695-generic-function` (UP047)][UP047] — these rules rewrite type aliases and generics
  to the [PEP 695] `type` statement and type parameter syntax, which Cython does not parse. Their
  fixes would turn a valid Cython file into one that does not compile, so they do not run on
  Cython.
- [`non-pep646-unpack` (UP044)][UP044] — Cython parses the legacy `Unpack[T]` syntax that this
  rule detects, but does not fully support the preferred [PEP 646] `*T` replacement. In particular,
  starred type arguments such as `Generic[*Shape]` are rejected. Ruff therefore cannot safely
  recommend or apply this modernization until Cython adds full [PEP 646] support.
- [`private-type-parameter` (UP049)][UP049] — Cython does not parse the [PEP 695] generic type
  parameter syntax (`class C[T]`, `def func[T](...)`) that this rule inspects. Ruff cannot run the
  rule because no matching Cython program or AST node exists yet.

Ruff reports the [PEP 695] `type` statement and type parameter lists in Cython files as syntax
errors, because Cython fails to compile them.

These limitations require upstream Cython language support before Ruff can enable the rules with
their normal behavior. For more details, see the [PEP 646] and [PEP 695] proposals.

To run the supported lint rules:

```console
ruff check --preview .
```

### Projects with position-sensitive tests

Some Cython projects, including Cython's own test suite, embed expected compiler diagnostics in
test files as a trailing `_ERRORS`, `_WARNINGS` or `_PERFORMANCE_HINTS` string of absolute
`line:col: message` entries, and some doctests hard-code `(line N)`. Fixes that add or remove
lines (such as `E30x`, `W391`, `F401`, `F811` and `E401`) or move columns (such as `E2xx` and
`E713`) shift those positions, so tests fail even though the code means the same thing. On the
Cython repository, about 120 tests failed from position shifts alone before this was mitigated.

To keep `ruff check --fix` safe on such files, list them in
[`per-file-ignores`](settings.md#lint_per-file-ignores) for the position-shifting rules only, so
all other diagnostics and fixes still apply:

```toml
[lint.per-file-ignores]
"tests/errors/**" = ["E2", "E3", "E401", "E703", "E713", "F401", "F811", "W391"]
"tests/run/tracebacks.pyx" = ["E2", "E3", "E401", "E703", "E713", "F401", "F811", "W391"]
```

`E703` is included because removing a `;` can delete the construct that a warning test checks. To
find files with an expected-diagnostics block, run:

```console
git grep -lE '^_(ERRORS|WARNINGS|PERFORMANCE_HINTS) *=' -- '*.pyx' '*.pxd' '*.pxi' '*.py'
```

Also list files whose positions other tests refer to, such as a cimported `.pxd` file or utility
code. Alternatively, add the files to [`extend-exclude`](settings.md#extend-exclude) to skip
fixes entirely, at the cost of also losing their diagnostics.

## Migrating from cython-lint

Many checks in [cython-lint](https://github.com/MarcoGorelli/cython-lint) map to existing Ruff
lint rules. Every existing Ruff rule corresponding to a cython-lint check runs on Cython;
none of these equivalents is Python-only. This does not mean that every rule in Ruff's full
Python catalogue supports Cython, or that the equivalent checks have identical behavior.
To check the overlapping problems, select these rules:

| cython-lint check                                    | Ruff rule                                  |
| ---------------------------------------------------- | ------------------------------------------ |
| assert statement with tuple condition                | [`F631`](rules/assert-tuple.md)            |
| comparison between constants                         | [`PLR0133`](rules/comparison-of-constant.md) |
| dangerous default value                              | [`B006`](rules/mutable-parameter-default.md) |
| dict key repeated                                    | [`F601`](rules/multi-value-repeated-key-literal.md) |
| dict key variable repeated                           | [`F602`](rules/multi-value-repeated-key-variable.md) |
| f-string without placeholders                        | [`F541`](rules/f-string-missing-placeholders.md) |
| if-statement with tuple condition                    | [`F634`](rules/if-tuple.md)                |
| late-binding closures                                | [`B023`](rules/function-uses-loop-variable.md) |
| loop control variable not used within the loop body  | [`B007`](rules/unused-loop-control-variable.md) |
| outer loop variable overwritten by inner loop        | [`PLW2901`](rules/redefined-for-or-with-target.md) |
| `pycodestyle` checks                                 | [`E`](rules.md#error-e), [`W`](rules.md#warning-w) |
| pointless string statement                           | [`PLW0105`](rules/pointless-string-statement.md) |
| repeated element in set                              | [`B033`](rules/duplicate-value.md)         |
| `.strip` with repeated characters                    | [`B005`](rules/strip-with-duplicate-characters.md) |
| unnecessary list index lookup                        | [`PLR1736`](rules/unnecessary-list-index-lookup.md) |
| unnecessary import alias                             | [`PLC0414`](rules/useless-import-alias.md) |
| variable defined but unused                          | [`F841`](rules/unused-variable.md)         |
| variable imported but unused                         | [`F401`](rules/unused-import.md)           |
| unnecessary `list`/`set`/`dict` + generator          | [`C400`](rules/unnecessary-generator-list.md), [`C401`](rules/unnecessary-generator-set.md), [`C402`](rules/unnecessary-generator-dict.md) |
| relative import (`--ban-relative-imports`)           | [`TID252`](rules/relative-imports.md)      |
| variable shadows global import                       | [`PLW0621`](rules/redefined-outer-name.md) |

For example, this configuration selects the main overlapping rule families. It also enables
additional Ruff checks and does not cover every cython-lint diagnostic. It uses `select` rather
than `extend-select` to replace Ruff's default selection, and sets `preview` at the top level
because that also makes Ruff discover `.pyx`, `.pxd`, and `.pxi` files:

```toml
[tool.ruff]
line-length = 88
preview = true

[tool.ruff.lint]
select = [
    "B005", "B006", "B007", "B023", "B033", "C400", "C401", "C402", "E", "F", "PLC0414",
    "PLR0133", "PLR1736", "PLW0105", "PLW0621", "PLW2901", "W",
]
```

The rules differ from cython-lint in a few ways:

- `PLW2901` also reports a loop variable that the loop body reassigns, not only one that an
  inner loop reuses.
- `PLW0621` reports a local name that shadows any module-level name, not only an import, and
  does not report the name of a pytest fixture.
- `PLW0105` reports a string after an assignment inside a function, which cython-lint accepts;
  only a string after an assignment at module or class level, or after a `cdef class`
  attribute, is an attribute docstring. The first string in a legacy `property` block or a
  `cppclass` is its docstring.
- `B006`, `B007`, and `F841` report diagnostics on Cython, but do not offer fixes there.
- Unused declarations and unpacked assignments can require `F842` and `RUF059` in addition to
  `F841`. List-comprehension variants of the collection-constructor checks use `C403`, `C404`,
  and `C411` rather than `C400`–`C402`.

### Checks not supported by Ruff

The following gaps are based on
[cython-lint's implementation](https://github.com/MarcoGorelli/cython-lint/blob/35dbc940c2bd4499ebf39aba00ad717e05cec9b5/cython_lint/cython_lint.py)
and its delegated pycodestyle 2.15.0 checks:

| cython-lint check | Ruff status |
| ---------------- | ----------- |
| Continuation indentation: `E122`, `E124`, `E125`, `E127`, `E128`, `E129`, `E131` | Not implemented for Python or Cython. `ruff format` normalizes continuation layout, but does not provide these lint diagnostics. |
| Standalone C function declared in a `.pxd` but implemented `inline` in the corresponding `.pyx` | No equivalent diagnostic. cython-lint warns that cross-module inlining will not occur and recommends moving the full inline implementation into the `.pxd`. This check is Cython-specific and is absent from cython-lint v0.21.1. |
| Comma after a base type, such as `cdef ndarray, arr` | No dedicated diagnostic. Cython reads this as two untyped names; Ruff can report unused local names, but does not detect the comma itself when those names are used or declared at module level. |

The continuation-indentation rules are tracked in
[#2402](https://github.com/astral-sh/ruff/issues/2402), with existing implementations proposed in
[#13585](https://github.com/astral-sh/ruff/pull/13585) and, for `E122`,
[#11349](https://github.com/astral-sh/ruff/pull/11349).

cython-lint explicitly excludes several other pycodestyle codes, including `E121`, `E123`,
`E126`, `E133`, `E704`, `W503`, and `W504`; their absence from Ruff is not a cython-lint
coverage gap. Selecting Ruff's entire `E` and `W` families also enables checks that cython-lint
excludes.

### Configuration and suppression

cython-lint's options map to Ruff settings:

| cython-lint                   | Ruff                                                                        |
| ----------------------------- | --------------------------------------------------------------------------- |
| `--max-line-length` (88)      | [`line-length`](settings.md#line-length) (88)                               |
| `--no-pycodestyle`            | leave `E` and `W` out of [`select`](settings.md#lint_select)                |
| `--ignore`                    | [`lint.ignore`](settings.md#lint_ignore)                                    |
| `--ban-relative-imports`      | select `TID252` and set [`ban-relative-imports`](settings.md#lint_flake8-tidy-imports_ban-relative-imports) to `"all"` |
| `--files`, `--exclude`        | [`include`](settings.md#include), [`extend-exclude`](settings.md#extend-exclude) (glob patterns rather than regular expressions) |
| `# no-cython-lint`            | `# noqa`, or `# noqa: <code>` to suppress specific rules                    |

To replace the `double-quote-cython-strings` hook, run `ruff format`, which uses double quotes by
default, or select [`Q000`](rules/bad-quotes-inline-string.md) to report single-quoted strings
in `ruff check`.

## Formatting

Cython formatting is available only in preview:

```console
ruff format --preview .
```

Every syntax node in Ruff's supported Cython language levels has a formatting rule. A file that
contains syntax from an unsupported language level is reported as an error and left unchanged.

The formatter follows Ruff's Python style where Python and Cython share syntax, with Cython-aware
formatting for declarations and expressions. In particular, it:

- attaches pointer stars to the declared name, such as `cdef int *pointer`;
- writes casts without extra spaces, such as `<int>value`;
- formats declaration suites and Cython blocks with consistent spacing and indentation; and
- prints one spelling for constructs Cython accepts in several: `const volatile` qualifiers,
  sign before width (`unsigned long`), the exception specification before `nogil`, upper-case
  integer suffixes (`10UL`), and `!=` for `<>`.

## Dependency analysis

[`ruff analyze graph`](configuration.md#full-command-line-interface) includes Cython sources when
preview is enabled. Besides Python imports, a Cython file depends on:

- the `.pxd` file each `cimport` reads, such as `pkg/decl.pxd` for `from pkg.decl cimport helper`,
  searched for in the same source roots as Python imports;
- its companion `.pxd`, such as `module.pxd` for `module.pyx`;
- every file it `include`s.

Declaration files bundled with Cython, such as `libc` and `cpython`, are not part of the analyzed
project and are not reported.

## Editor support

Ruff's language server recognizes the `cython` language ID for diagnostics, fixes, import
organization, and formatting. Editor integrations still need to register `.pyx`, `.pxd`, and
`.pxi` as supported file types and attach Ruff to those documents. This registration is controlled
by the editor extension or language-client configuration, not by `ruff server`. As on the command
line, documents are treated as Cython only when preview is enabled for the tool handling the request;
otherwise they are handled as Python, and a document whose language ID is `cython` is handled as
before Cython support existed.

## Feedback

Cython support is experimental and may change while it remains in preview. Please
[report issues](https://github.com/astral-sh/ruff/issues/new) with a minimal Cython source file, the
Ruff command or editor action used, and the observed output.

[UP040]: https://docs.astral.sh/ruff/rules/non-pep695-type-alias/
[UP044]: https://docs.astral.sh/ruff/rules/non-pep646-unpack/
[UP046]: https://docs.astral.sh/ruff/rules/non-pep695-generic-class/
[UP047]: https://docs.astral.sh/ruff/rules/non-pep695-generic-function/
[UP049]: https://docs.astral.sh/ruff/rules/private-type-parameter/
[PEP 646]: https://peps.python.org/pep-0646/
[PEP 695]: https://peps.python.org/pep-0695/