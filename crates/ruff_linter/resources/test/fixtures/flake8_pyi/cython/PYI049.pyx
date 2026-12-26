# PYI049: unused-private-typed-dict
from typing import TypedDict

# Module-level - reported
class _PrivateDict(TypedDict):  # PYI049
    name: str
    age: int

class _UsedDict(TypedDict):
    value: str

def process(d: _UsedDict) -> None:
    pass

class PublicDict(TypedDict):
    field: int

# Cdef function - gap (rule doesn't report on classes defined inside functions)
cdef void cdef_func():
    class _LocalDict(TypedDict):  # PYI049
        name: str

# Cpdef function - not-applicable (closures inside cpdef functions not yet supported)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cdef class - not-applicable (cdef classes cannot have nested class definitions)
# not-applicable(cdef class): cython error "class definition not allowed here"
