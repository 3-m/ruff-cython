# RUF022: unsorted-dunder-all
# not-applicable(cdef, cpdef, cdef class): rule scope "Checks for `__all__` definitions that are not ordered"

# Python baseline: should trigger
__all__ = ["d", "c", "b", "a"]  # RUF022

# Module-level __all__ in Cython: should trigger
__all__ += ["z", "y", "x"]  # RUF022

# OK: sorted
__all__ = ["a", "b", "c", "d"]

# OK: not assigned
some_list = ["d", "c", "b", "a"]

# Negative case: empty list
__all__ = []

# Cython constructs: __all__ is module-level only
cdef void c_func():
    pass

cpdef void cp_func():
    pass

cdef class MyCyClass:
    pass
