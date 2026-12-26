# PYI034: non-self-return-type
from typing import Any

# Python baseline
class MyClass:
    def __new__(cls, x: int) -> MyClass: ...  # PYI034
    def __enter__(self) -> MyClass: ...  # PYI034
    def __iadd__(self, other: int) -> MyClass: ...  # PYI034

# Cdef function - reported (rule checks methods in classes inside functions)
cdef void cdef_func():
    class LocalClass:
        def __new__(cls, x: int) -> 'LocalClass': ...  # PYI034
        def __enter__(self) -> 'LocalClass': ...  # PYI034
        def __iadd__(self, other: int) -> 'LocalClass': ...  # PYI034

# Cpdef function - not-applicable (closures inside cpdef functions not yet supported)
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Cdef class - reported
# Note: __new__ is not applicable to cdef classes (use __cinit__ instead)
cdef class CdefClass:
    def __enter__(self) -> CdefClass: ...  # PYI034
    def __iadd__(self, other: int) -> CdefClass: ...  # PYI034

# A locally resolved extension base does not prevent using Self.
cdef class DerivedClass(CdefClass):
    def __enter__(self) -> DerivedClass: ...  # PYI034
    def __iadd__(self, other: int) -> DerivedClass: ...  # PYI034
    async def __aenter__(self) -> DerivedClass: ...  # PYI034

cdef class Grandchild(DerivedClass):
    def __enter__(self) -> Grandchild: ...  # PYI034

# Unknown bases and metaclasses still cannot safely use Self.
cdef class UnknownBase(Unknown):
    def __enter__(self) -> UnknownBase: ...  # no diagnostic

cdef class Meta(type):
    def __enter__(self) -> Meta: ...  # no diagnostic

cdef class DerivedMeta(Meta):
    def __enter__(self) -> DerivedMeta: ...  # no diagnostic

cdef class DerivedUnknown(UnknownBase):
    def __enter__(self) -> DerivedUnknown: ...  # no diagnostic

# A class attribute must not change how an ancestor's base is resolved.
cdef class ShadowedUnknownBase(UnknownBase):
    Unknown = CdefClass
    def __enter__(self) -> ShadowedUnknownBase: ...  # no diagnostic

# Nor may an attribute hide the metaclass base of an ancestor.
cdef class ShadowedMetaclassBase(Meta):
    type = CdefClass
    def __enter__(self) -> ShadowedMetaclassBase: ...  # no diagnostic

from typing import final

@final
cdef class FinalDerived(CdefClass):
    def __enter__(self) -> FinalDerived: ...  # no diagnostic
