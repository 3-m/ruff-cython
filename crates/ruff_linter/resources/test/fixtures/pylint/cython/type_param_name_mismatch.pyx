# PLC0132 - type-param-name-mismatch
# Should fire when TypeVar name doesn't match variable name

from typing import TypeVar

# Python cases: name mismatch (should fire)
T = TypeVar("U")  # PLC0132
X = TypeVar("Y", covariant=True)  # PLC0132

# Cython cases: name mismatch in cdef
cdef function_scope():
    Z = TypeVar("A")  # PLC0132

# cpdef function: name mismatch
cpdef function_scope_cpdef():
    W = TypeVar("Q")  # PLC0132

# cdef class: name mismatch
cdef class MyClass:
    def method_scope(self):
        B = TypeVar("C")  # PLC0132

# No diagnostic: names match
T_correct = TypeVar("T_correct")
U_co = TypeVar("U_co", covariant=True)
V = TypeVar("V")

# No diagnostic: ParamSpec and TypeVarTuple (similar rules apply)
from typing import ParamSpec
P = ParamSpec("P")
