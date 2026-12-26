from typing import Literal

# Python case - should fire (nested Literal in type annotation)
y: Literal[1, Literal[1]]  # RUF041
z: Literal[1, Literal[2, 1]]  # RUF041

# OK
x: Literal[1, 2, 3]
w: Literal["a", "b"]

# Another nested case - should fire
result: Literal["x", Literal["x"]]  # RUF041

# Nested literals with multiple levels (should fire)
my_type: Literal[1, Literal[2, 1]]  # RUF041

# OK
attr2: Literal[1, 2]
attr3: Literal["a", "b", "c"]

# Negative case: not a Literal
attr4: int | str

# Cython: cdef function with nested Literal
cdef void c_func(x: Literal[1, Literal[1]]):  # RUF041
    pass

# Cython: cpdef function with nested Literal
cpdef void cp_func(y: Literal[1, Literal[2, 1]]):  # RUF041
    pass

# Cython: cdef class method with nested Literal
cdef class NestedLiteralClass:
    def method(self, x: Literal[1, Literal[1]]):  # RUF041
        """Method in cdef class is regular Python def"""
        pass
