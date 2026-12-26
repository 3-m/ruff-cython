from typing import Union

# Python case - should fire
def func1(arg: None | int):  # RUF036
    pass

def func2() -> None | int:  # RUF036
    pass

# OK - None at end
def func3(arg: int | None):
    pass

# Another Python case - should fire
def func4(arg: None | str):  # RUF036
    pass

def func5() -> None | float:  # RUF036
    pass

# OK
def func6(arg: int | None):
    pass

def func7(arg: str | None):
    pass

# Cython: cdef function with None at start (should fire)
cdef void c_func_bad(x: None | int = None):  # RUF036
    pass

# Cython: cdef function with None at end (OK)
cdef void c_func_ok(y: int | None = None):
    pass

# Cython: cpdef function with None at start (should fire)
cpdef void cp_func_bad(z: None | str = None):  # RUF036
    pass

# Cython: cpdef function with None at end (OK)
cpdef void cp_func_ok(w: str | None = None):
    pass

# Cython: cdef class method
cdef class UnionClass:
    def method_bad(self, arg: None | int):  # RUF036
        pass
    
    def method_ok(self, arg: int | None):
        pass
