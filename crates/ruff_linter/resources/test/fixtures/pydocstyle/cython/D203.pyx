# D203: incorrect blank line before class docstring
# not-applicable(cdef, cpdef): rule scope "Checks for docstrings on class definitions that are not preceded by a"

class NoBlank:
    """Missing blank line before docstring."""  # D203
    pass

class WithBlank:

    """Has blank line before docstring."""
    pass

cdef class CythonNoBlank:
    """Cython class - missing blank line."""  # D203
    pass

cdef class CythonWithBlank:

    """Cython class - with blank line."""
    pass
