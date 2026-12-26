# PLC0131 - type-bivariance
# Should fire when TypeVar is both covariant and contravariant

from typing import TypeVar

# Python cases: bivariant TypeVar (should fire)
T = TypeVar("T", covariant=True, contravariant=True)  # PLC0131
U = TypeVar("U", contravariant=True, covariant=True)  # PLC0131

# Cython cases: bivariant TypeVar in cdef scope
cdef function_scope():
    V = TypeVar("V", covariant=True, contravariant=True)  # PLC0131

# cpdef function: bivariant TypeVar
cpdef function_scope_cpdef():
    W = TypeVar("W", covariant=True, contravariant=True)  # PLC0131

# cdef class: bivariant TypeVar
cdef class MyClass:
    def method_scope(self):
        X = TypeVar("X", covariant=True, contravariant=True)  # PLC0131

# No diagnostic: covariant only
T_co = TypeVar("T_co", covariant=True)

# No diagnostic: contravariant only
U_contra = TypeVar("U_contra", contravariant=True)

# No diagnostic: invariant (default)
V_inv = TypeVar("V_inv")

# No diagnostic: with bounds (covariant=False, contravariant=False is default)
W_bound = TypeVar("W_bound", bound=int)
