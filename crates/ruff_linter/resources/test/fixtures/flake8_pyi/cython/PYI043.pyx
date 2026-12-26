# PYI043: t-suffixed-type-alias
from typing import TypeAlias

# Module-level - reported
_MyT: TypeAlias = int  # PYI043

MyT: TypeAlias = str

# Test in cdef function
cdef void cdef_func():
    _FuncT: TypeAlias = str  # PYI043

# Test in cpdef function
cpdef void cpdef_func():
    _FuncT: TypeAlias = str  # PYI043

# Test in cdef class
cdef class CdefClass:
    _ClassT: TypeAlias = str  # PYI043
