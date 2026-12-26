# TC003: typing-only-standard-library-import
# A standard library module name is classified stdlib by default, without needing
# project configuration.

def f():
    import os  # TC003

    x: os

# Python negative case: runtime use (should not fire)
def f2():
    import os

    print(os)

# Cython cdef function - gap: rule does not report inside cdef
cdef void cdef_func():
    import os  # TC003
    x: os

# Cython cpdef function - gap: rule does not report inside cpdef
cpdef void cpdef_func():
    import os  # TC003
    y: os

# Cython context: cdef class method
cdef class Example:
    def method(self):
        import os  # TC003

        z: os

# Module-level import: the fix stays a type-checking block, because Cython does not
# compile PEP 810 `lazy import` statements.
import json  # TC003

def g(value: json):
    pass
