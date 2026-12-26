# PYI046: unused-private-protocol
from typing import Protocol

# Module-level - reported
class _PrivateProto(Protocol):  # PYI046
    def method(self) -> int: ...

class PublicProto(Protocol):
    def method(self) -> int: ...

class _UsedProto(Protocol):
    def method(self) -> str: ...

def uses_proto(p: _UsedProto) -> None:
    pass

# Python function - a private protocol local to a function is reported
def python_func():
    class _LocalProto(Protocol):  # PYI046
        def method(self) -> int: ...

# Cdef function - a private protocol local to a function is reported
cdef void cdef_func():
    class _LocalProto(Protocol):  # PYI046
        def method(self) -> int: ...

# Cpdef function - not-applicable (closures inside cpdef functions not yet supported)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cdef class - a class can't be nested directly in the body, but a method can define one
cdef class Holder:
    def py_method(self):
        class _MethodProto(Protocol):  # PYI046
            def method(self) -> int: ...

    cdef void c_method(self):
        class _CMethodProto(Protocol):  # PYI046
            def method(self) -> int: ...
