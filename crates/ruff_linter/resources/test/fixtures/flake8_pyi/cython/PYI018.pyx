# PYI018: unused-private-type-var
from typing import ParamSpec, TypeVar

# Module-level - reported
_UnusedAtModule = TypeVar("_UnusedAtModule")  # PYI018

# Negative cases: a used private TypeVar and a public one
_Used = TypeVar("_Used")
PublicT = TypeVar("PublicT")

def uses_private(x: _Used) -> _Used:
    return x

# Python baseline - reported
def py_func():
    _T = TypeVar("_T")  # PYI018
    return 1

# Cdef function - reported; the fix replaces a lone statement with `pass`
cdef void cdef_func():
    _T = TypeVar("_T")  # PYI018

# Cpdef function - reported
cpdef void cpdef_func():
    _P = ParamSpec("_P")  # PYI018
    return

# Cdef class - reported in methods
cdef class Holder:
    def method(self):
        _T = TypeVar("_T")  # PYI018
        return 1

    cdef void c_method(self):
        _T = TypeVar("_T")  # PYI018
