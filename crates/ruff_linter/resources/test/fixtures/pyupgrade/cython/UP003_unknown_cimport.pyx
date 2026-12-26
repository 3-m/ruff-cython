from __future__ import annotations

import builtins as b
from builtins import type as builtin_type
# This use precedes the wildcard cimport, so its builtin identity is known.
type(2)  # UP003

from project_types cimport *

type(1)  # no diagnostic
def example():
    return type(1)  # no diagnostic

def annotated() -> type(1):  # no diagnostic
    return None

b.type(1)  # UP003
builtin_type(1)  # UP003
