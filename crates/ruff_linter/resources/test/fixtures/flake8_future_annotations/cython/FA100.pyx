# Test FA100: future-rewritable-type-annotation
# Fires on typing.List/Dict/etc.-style generics used without a future import; a bare
# PEP 585 builtin generic like `list[int]` is not itself flagged by this rule.
# gapcheck: --target-version py37

from typing import List, Dict

# Python baseline - should fire: typing.List/Dict without future import
def foo(x: List[int]) -> Dict[str, int]:  # FA100
    return {}

# Python negative case - bare list (PEP 585 style) is NOT flagged by FA100
def foo_bare(x: list[int]) -> dict[str, int]:  # OK
    return {}

# Cython cpdef function - should fire on parameter and return type
cpdef cpdef_func(x: List[int]):  # FA100
    return {}

# Cython cdef function - should fire on parameter
cdef cdef_func(x: List[int]):  # FA100
    return {}

# Cython cdef class method
cdef class MyClass:
    def method(self, x: List[str]) -> Dict[str, int]:  # FA100
        return {}
    
    cdef cdef_method(self, x: List[str]):  # FA100
        return {}
    
    cpdef cpdef_method(self, x: List[str]):  # FA100
        return {}
