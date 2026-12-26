# PYI041: redundant-numeric-union
from typing import Union

cimport cython

# not-applicable(cdef): Cython parameter annotations are executable C type declarations
# not-applicable(cpdef): Cython parameter annotations are executable C type declarations
# not-applicable(cdef class): Cython parameter annotations are executable C type declarations

# The simplified `float | bool` is still a union, which Cython keeps as a Python object.
def func1(arg: int | float | bool) -> None: ...  # PYI041

# The default does not change the Cython typing semantics.
def func2(arg: float | int = None) -> None: ...

# cdef function with a Python annotation
cdef void check_cdef(x: Union[int, float]):
    pass

# cpdef function with a Python annotation
cpdef void check_cpdef(y: int | float):
    pass

cdef class MyClass:
    cdef void method_cdef(self, a: Union[int, float]):
        pass

    def method_def(self, arg: Union[int, float, bool]) -> None:  # PYI041
        pass

# Negative case: no redundant union
def negative_case(x: Union[float, str]) -> None:
    pass

# Variadic parameters are always Python objects in Cython.
def variadic_args(*args: int | float) -> None: ...  # PYI041
def variadic_kwargs(**kwargs: int | float) -> None: ...  # PYI041


# The simplified annotation stays a union, which Cython keeps as a Python object.
def still_a_union(value: int | float | str):  # PYI041
    return value


def still_a_typing_union(value: Union[int, float, str]):  # PYI041
    return value


# Directive decorators also apply to C functions and extension types.
@cython.annotation_typing(False)
cdef void cdef_disabled(value: int | float):  # PYI041
    pass


@cython.annotation_typing(False)
cdef class ExtensionDisabled:
    def method(self, value: int | float):  # PYI041
        pass

    cdef void c_method(self, value: int | float):  # PYI041
        pass
