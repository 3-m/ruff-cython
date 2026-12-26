# PYI019: custom-type-var-for-self
from typing import TypeVar

_S = TypeVar("_S", bound="PyClass")

# Python baseline - reported
class PyClass:
    def bad_instance_method(self: _S, arg: bytes) -> _S:  # PYI019
        return self

    @classmethod
    def bad_class_method(cls: type[_S], arg: int) -> _S:  # PYI019
        return cls()

# Cdef function - reported for a method of a class defined inside it
cdef void cdef_func():
    class LocalClass:
        def bad_instance_method(self: _S) -> _S:  # PYI019
            return self

# Cpdef function - not-applicable (closures inside cpdef functions not yet supported)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cdef class - reported
cdef class Holder:
    def bad_instance_method(self: _S, arg: bytes) -> _S:  # PYI019
        return self

    @classmethod
    def bad_class_method(cls: type[_S]) -> _S:  # PYI019
        return cls()

    def good_instance_method(self, arg: bytes) -> Holder:
        return self

# A cdef class with a base might extend a metaclass, so its methods aren't checked
cdef class Derived(Holder):
    def instance_method(self: _S) -> _S:  # no diagnostic
        return self
