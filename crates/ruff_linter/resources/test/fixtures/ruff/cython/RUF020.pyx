# RUF020: never-union

from typing import Never, Union

# Python context: should trigger
x: Union[Never, int]  # RUF020
y: Never | int  # RUF020

# Cython context: Python-level type annotations
def python_types() -> Union[Never, str]:  # RUF020
    pass

def cython_type() -> Never | int:  # RUF020
    pass

# cdef function - also reports local annotations
cdef void cdef_types():
    z: Union[Never, str]  # RUF020
    pass

# cpdef function - also reports local annotations
cpdef void cpdef_types():
    z: Never | int  # RUF020
    pass

# Cython context: cdef class method with type annotation
cdef class MyClass:
    def method(self) -> Never | str:  # RUF020
        pass

# No diagnostic: Just Never, not in a union
z: Never

# No diagnostic: Union without Never
a: Union[int, str]
b: int | str
