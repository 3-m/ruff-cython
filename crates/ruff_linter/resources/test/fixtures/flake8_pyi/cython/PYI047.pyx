# PYI047: unused-private-type-alias
from typing import TypeAlias

# Module-level - reported
_PrivateType: TypeAlias = int  # PYI047

_UsedType: TypeAlias = str

def get_value() -> _UsedType:
    return "test"

PublicType: TypeAlias = list

# Python function - rule reports here
def python_func():
    _private_local: TypeAlias = int  # PYI047

# Cdef function - rule doesn't run on CFunction scope in .pyx files
cdef void cdef_func():
    _private_local: TypeAlias = int  # PYI047

# Cpdef function - rule doesn't run on CFunction scope in .pyx files
cpdef void cpdef_func():
    _private_local: TypeAlias = int  # PYI047

# Cdef class - the class body isn't checked, as in a Python class, but its methods are
cdef class CdefClass:
    _private_class_type: TypeAlias = int

    def py_method(self):
        _private_method_local: TypeAlias = int  # PYI047

    cdef void c_method(self):
        _private_c_method_local: TypeAlias = int  # PYI047
