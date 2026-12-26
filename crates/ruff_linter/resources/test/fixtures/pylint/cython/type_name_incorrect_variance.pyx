# PLC0105 - type-name-incorrect-variance
# Should fire on TypeVar with incorrect variance naming

from typing import TypeVar

# Python cases: incorrect variance naming (should fire)
T = TypeVar("T", covariant=True)  # PLC0105
U = TypeVar("U", contravariant=True)  # PLC0105
V_co = TypeVar("V_co")  # PLC0105

# Cython cases: incorrect variance in cdef (should also fire)
W = TypeVar("W", covariant=True)  # PLC0105

# No diagnostic: correct naming
T_co = TypeVar("T_co", covariant=True)
U_contra = TypeVar("U_contra", contravariant=True)
V = TypeVar("V")
X = TypeVar("X", bound=int)

# cdef function: TypeVar with incorrect variance
cdef function_scope():
    Y = TypeVar("Y", covariant=True)  # PLC0105

# cpdef function: TypeVar with incorrect variance
cpdef function_scope_cpdef():
    Z = TypeVar("Z", contravariant=True)  # PLC0105

# cdef class: TypeVar with incorrect variance
cdef class MyClass:
    def method_scope(self):
        A = TypeVar("A", covariant=True)  # PLC0105
