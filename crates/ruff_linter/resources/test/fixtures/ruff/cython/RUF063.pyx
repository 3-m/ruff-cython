# RUF063: accessing __annotations__ via __dict__
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python case - should fire
class Foo:
    annotations = Foo.__dict__.get("__annotations__", {})  # RUF063

class Bar:
    annot = Bar.__dict__["__annotations__"]  # RUF063

# Inside Python class
class CythonClass:
    x = CythonClass.__dict__.get("__annotations__")  # RUF063

# Negative case: not accessing __annotations__
class Neg:
    x = Neg.__dict__.get("__dict__")  # No violation

# Cython: cdef function with nested class - should fire
cdef void cdef_test():
    class DefFoo:
        annotations = DefFoo.__dict__.get("__annotations__", {})  # RUF063

# Cython: cdef class with class-level code - should fire
cdef class MyCythonClass:
    annotations = MyCythonClass.__dict__.get("__annotations__", {})  # RUF063
