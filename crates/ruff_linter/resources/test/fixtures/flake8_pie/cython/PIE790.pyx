# PIE790: unnecessary-placeholder - pass/ellipsis in non-empty blocks

# Python baseline
def python_func():
    """Docstring."""
    pass  # PIE790

# cdef function
cdef void cdef_func():
    """Docstring."""
    pass  # PIE790

# cpdef function
cpdef void cpdef_func():
    """Docstring."""
    pass  # PIE790


# cdef class
cdef class CythonClass:
    """Docstring."""
    pass  # PIE790

# Negative: pass is only statement
def empty_func():
    pass

# Negative: ellipsis in type-checking block
if False:  # TYPE_CHECKING
    ...

