# D421: property-docstring-starts-with-verb
# Python case
class Foo:
    @property
    def value(self):
        """Value of the gizmo."""
        return self._value


# Cython cdef function case
# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
cdef int cdef_value():
    """Value of the gizmo."""
    return 42


# Cython cpdef function case
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."
cpdef int cpdef_value():
    """Value of the gizmo."""
    return 42


# Cython cdef class with property
cdef class CyFoo:
    cdef int _value

    @property
    def value(self):
        """Returns the value."""  # D421
        return self._value
