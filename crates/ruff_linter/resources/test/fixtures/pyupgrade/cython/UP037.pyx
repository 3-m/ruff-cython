# UP037: quoted_annotation
# Fires on unnecessary quotes in annotations (with __future__ import annotations)

from __future__ import annotations

# Python baseline case - should fire
def func(x: "int") -> "str":  # UP037
    return str(x)

# Python baseline case 2
def func2(y: "float") -> "None":  # UP037
    pass

# Cython context: cdef function with quoted parameter annotations
cdef str cdef_func(x: "int"):  # UP037
    return str(x)

# Cython context: cpdef function with quoted parameter annotations
cpdef str cpdef_func(x: "int"):  # UP037
    return str(x)

# Cython context: cdef class with def method
cdef class AnnotationChecker:
    # def method in cdef class (Python context)
    def def_method(self, x: "int") -> "str":  # UP037
        return str(x)

# Negative case: no diagnostic on other patterns
def unquoted(x: int) -> str:
    return str(x)
