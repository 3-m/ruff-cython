# PYI055: unnecessary-type-union
from typing import Union

# Python baseline - reported
def py_func(x: type[int] | type[str]):  # PYI055
    pass

def py_func_typing_union(x: Union[type[int], type[str], bytes]):  # PYI055
    pass

# Cdef function - reported
cdef void cdef_func(x: type[int] | type[str]):  # PYI055
    pass

# Cpdef function - reported
cpdef void cpdef_func(x: Union[type[int], type[str]]):  # PYI055
    pass

# Cdef class - reported
cdef class Holder:
    def method(self, x: type[int] | type[str] | None):  # PYI055
        pass

    cdef void c_method(self, x: type[int] | type[str]):  # PYI055
        pass

# Module-level - reported
field: type[int] | type[str]  # PYI055

# Negative cases: a single `type` member, or already combined
def no_redundancy(x: type[int] | str, y: type[int | str]):
    pass
