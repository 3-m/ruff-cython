"""Compare the trees that the Cython compiler parses from two source files.

Usage: python cython_tree.py <original> <formatted> [--cplus]

Run with the pinned Cython checkout on `sys.path`. Exit status:

    0  the trees are equal
    1  the trees differ; the first difference is printed on stdout
    2  Cython rejected the original source
    3  Cython rejected the formatted source
    4  the helper itself failed (bad usage, unreadable file, bug); see stderr

Statuses 2 and 3 are findings about the sources; status 4 means no comparison happened.
Source positions are ignored, and so are the rewrites Ruff's formatter makes on
purpose without changing meaning; each normalization below names the formatter behavior it allows.
Everything else is compared exactly.
"""

from __future__ import annotations

import sys
import traceback
from io import StringIO
from pathlib import Path

from Cython.Compiler import Errors, Parsing
from Cython.Compiler.Nodes import Node
from Cython.Compiler.Scanning import FileSourceDescriptor, PyrexScanner
from Cython.Compiler.TreeFragment import StringParseContext

# Positions, and analysis results that the parser does not fill in.
# `UnicodeNode.bytes_value` is meaningful because Cython uses it for C string coercion.
SKIP_ATTRS = {"pos", "end_pos", "entry", "scope", "local_scope", "type"}


def normalize_doc(value: str) -> str:
    # The formatter re-indents docstrings and strips their trailing whitespace.
    return "\n".join(line.strip() for line in str(value).strip().splitlines()).strip()


def is_docstring(stat) -> bool:
    expr = getattr(stat, "expr", None)
    return type(stat).__name__ == "ExprStatNode" and type(expr).__name__ in {
        "UnicodeNode",
        "StringNode",
    }


def merge_literal_parts(values: list) -> list:
    # The formatter joins implicitly concatenated f-strings, which merges adjacent literal parts
    # without changing the resulting string.
    merged: list = []
    for part in values:
        if type(part).__name__ == "UnicodeNode":
            if not part.value:
                continue
            if merged and isinstance(merged[-1], str):
                merged[-1] += part.value
                continue
            merged.append(str(part.value))
        else:
            merged.append(part)
    return merged


def dump(node, memo, active) -> str:
    # Cython trees share subtrees and hold back-references, so results are memoized by identity
    # and an object already on the current path is printed as a cycle marker.
    if isinstance(node, (str, bytes, int, float, bool)) or node is None:
        return repr(node)
    if not isinstance(node, (Node, list, tuple, dict)):
        return type(node).__name__
    key = id(node)
    if key in memo:
        return memo[key][1]
    if key in active:
        return "<cycle>"
    active.add(key)
    if isinstance(node, Node):
        kind = type(node).__name__
        fields = []
        for name in sorted(vars(node)):
            if name in SKIP_ATTRS or name.startswith("_"):
                continue
            value = getattr(node, name)
            if (
                name in {"doc", "docstring"}
                and isinstance(value, (str, bytes))
                and value
            ):
                text = value if isinstance(value, str) else value.decode("latin1")
                fields.append(f"{name}=DOC({normalize_doc(text)})")
            elif name in {"doc", "docstring"} and isinstance(
                getattr(value, "value", None), str
            ):
                fields.append(f"{name}=DOC({normalize_doc(value.value)})")
            elif name == "value" and kind in {"IntNode", "ImagNode", "HexNode"}:
                # The formatter normalizes the case of hex digits and prefixes.
                fields.append(f"value={str(value).lower().replace('_', '')}")
            elif name == "value" and kind == "FloatNode":
                # The formatter writes `1.` as `1.0` and `1E5` as `1e5`.
                fields.append(f"value={float(str(value).replace('_', ''))!r}")
            elif name == "values" and kind == "JoinedStrNode":
                fields.append(
                    f"values={dump(merge_literal_parts(value), memo, active)}"
                )
            elif (
                name == "stats"
                and isinstance(value, list)
                and value
                and is_docstring(value[0])
            ):
                rest = dump(value[1:], memo, active)[1:]
                fields.append(
                    f"stats=[DOC({normalize_doc(value[0].expr.value)}), {rest}"
                )
            else:
                fields.append(f"{name}={dump(value, memo, active)}")
        result = f"{kind}({', '.join(fields)})"
    elif isinstance(node, dict):
        items = sorted(node.items(), key=lambda item: str(item[0]))
        result = (
            "{" + ", ".join(f"{k}: {dump(v, memo, active)}" for k, v in items) + "}"
        )
    elif len(node) == 3 and type(node[0]).__name__.endswith("SourceDescriptor"):
        result = "POS"
    else:
        result = "[" + ", ".join(dump(item, memo, active) for item in node) + "]"
    active.discard(key)
    # The node is stored too: dumped temporaries (merged f-string parts, list slices) would
    # otherwise be freed and their identity reused by an unrelated object.
    memo[key] = (node, result)
    return result


class Rejected(Exception):
    """Cython's parser refused the source."""


def tree(path: Path, cplus: bool = False) -> str:
    # Mirrors `TreeFragment.parse_from_strings`, but with a file source: Cython refuses to parse
    # functions from string sources.
    Errors.init_thread()
    # Echo reported errors to stderr, so a rejection explains itself.
    Errors.open_listing_file(None)
    # Both files are parsed under one module name, because the formatted copy is usually a
    # differently named file.
    name = "module"
    context = StringParseContext(name, cpp=cplus)
    position = (FileSourceDescriptor(str(path)), 1, 0)
    scope = context.find_module(name, pos=position, need_pxd=False)
    scanner = PyrexScanner(
        StringIO(path.read_text(encoding="utf-8")),
        FileSourceDescriptor(str(path)),
        source_encoding="UTF-8",
        scope=scope,
        context=context,
        initial_pos=position,
    )
    ctx = Parsing.Ctx(allow_struct_enum_decorator=False)
    try:
        # `p_module` also reads the `# cython:` directive comments that `p_code` skips.
        parsed = Parsing.p_module(scanner, path.suffix == ".pxd", name, ctx=ctx)
    except Errors.CompileError as error:
        raise Rejected(str(error)) from error
    if Errors.get_errors_count():
        # Cython has already printed the errors it reported.
        raise Rejected("")
    return dump(parsed, {}, set())


def main() -> int:
    if len(sys.argv) not in (3, 4) or (len(sys.argv) == 4 and sys.argv[3] != "--cplus"):
        raise SystemExit(f"usage: {sys.argv[0]} <original> <formatted> [--cplus]")
    cplus = len(sys.argv) == 4
    try:
        before = tree(Path(sys.argv[1]), cplus)
    except Rejected as error:
        if str(error):
            print(error, file=sys.stderr)
        return 2
    try:
        after = tree(Path(sys.argv[2]), cplus)
    except Rejected as error:
        if str(error):
            print(error, file=sys.stderr)
        return 3
    if before == after:
        return 0
    index = next(
        (i for i, (a, b) in enumerate(zip(before, after)) if a != b),
        min(len(before), len(after)),
    )
    print(f"original:  ...{before[max(0, index - 120) : index + 120]}...")
    print(f"formatted: ...{after[max(0, index - 120) : index + 120]}...")
    return 1


def run() -> int:
    # An uncaught exception would exit with status 1, which means "the trees differ".
    try:
        return main()
    except SystemExit as exit_:
        print(exit_.code, file=sys.stderr)
        return 4
    except Exception:  # ruff: ignore[catch-exception-or-base-exception]
        traceback.print_exc()
        return 4


if __name__ == "__main__":
    sys.exit(run())
