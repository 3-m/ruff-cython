# D204: incorrect blank line after class docstring
# not-applicable(cdef, cpdef): rule scope "Checks for class methods that are not separated from the class's docstring"

class NoBlank:
    """Docstring without blank line after."""  # D204
    pass

class WithBlank:
    """Docstring with blank line after."""

    pass

cdef class CythonNoBlank:
    """Cython docstring without blank line."""  # D204
    pass

cdef class CythonWithBlank:
    """Cython docstring with blank line."""

    pass
