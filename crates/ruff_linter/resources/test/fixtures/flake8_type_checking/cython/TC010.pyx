from __future__ import annotations
from typing import TypeVar

# Python def baseline: module-level annotation
x: "int" | str

# Python baseline: TypeVar with string union (should fire)
OldS = TypeVar('OldS', int | 'str', str)  # TC010

# Negative case: inside function body, should NOT fire
def func():
    y: "int" | str

# Local TypeVar in function (should fire)
def func_with_local_typevar():
    LocalT = TypeVar('LocalT', int | 'str', str)  # TC010

# Cdef variable with string union in annotation (module-level)
cdef_var: "int" | str

# Another module-level annotation
another: "bool" | int

# cdef function with local TypeVar (should fire)
cdef cdef_with_local_typevar():
    CdefT = TypeVar('CdefT', int | 'str', str)  # TC010
    x: "int" | str
    pass

# cpdef function with local TypeVar (should fire)
cpdef cpdef_with_local_typevar():
    CpdefT = TypeVar('CpdefT', int | 'str', str)  # TC010
    y: 'str' | int
    pass

# cdef class with TypeVar in class body
cdef class MyCdef:
    # Class-level annotation with string union
    field: "int" | str
    
    # TypeVar defined in cdef class body (should fire)
    ClassT = TypeVar('ClassT', int | 'str', str)  # TC010
    
    # Regular def method with parameter annotation
    def def_method(self, v: "int" | float) -> None:
        pass
    
    # Method with local TypeVar (should fire)
    def method_with_local_typevar(self):
        MethodT = TypeVar('MethodT', int | 'str', str)  # TC010
        local_var: "str" | int
