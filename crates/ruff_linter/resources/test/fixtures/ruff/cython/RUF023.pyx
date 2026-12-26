# RUF023: unsorted-dunder-slots

# Python context: unsorted slots
class PythonClass:
    __slots__ = ("zebra", "ant")  # RUF023

# Regular Python class in Cython context
class CythonPythonClass:
    __slots__ = ("z", "b", "a")  # RUF023

# cdef class with unsorted __slots__ - also reports
cdef class CythonClass:
    __slots__ = ("z", "x", "a")  # RUF023

# Sorted slots (no diagnostic)
class SortedClass:
    __slots__ = ("a", "b", "z")

# cdef/cpdef functions cannot have __slots__ (not in class scope)
# not-applicable(cdef, cpdef): rule scope "in a class scope"
