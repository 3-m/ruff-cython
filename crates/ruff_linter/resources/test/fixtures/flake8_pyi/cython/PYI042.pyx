# PYI042: snake-case-type-alias
from typing import TypeAlias

# Module-level - reported
my_type: TypeAlias = int  # PYI042

MyType: TypeAlias = str

# Cdef function - reported (rule checks type aliases at all scopes)
cdef void cdef_func():
    my_local_type: TypeAlias = int  # PYI042

# Cpdef function - reported (rule checks type aliases at all scopes)
cpdef void cpdef_func():
    my_local_type: TypeAlias = int  # PYI042

# Cdef class - reported (rule checks class-level attributes)
cdef class CdefClass:
    my_class_type: TypeAlias = int  # PYI042
