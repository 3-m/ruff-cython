# D402: signature-in-docstring

def python_func():
    # v D402
    """python_func(). Toggle the gizmo."""
    pass

# Cdef function (function-only, should trigger)
cdef int cdef_func():
    # v D402
    """cdef_func(). Toggle the gizmo."""
    return 0

# Cpdef function (function-only, should trigger)
cpdef int cpdef_func():
    # v D402
    """cpdef_func(). Toggle the gizmo."""
    return 0

# Cdef class methods
cdef class CythonClass:
    cdef void cdef_method(self):
        # v D402
        """cdef_method(). Toggle the gizmo."""
        pass

    cpdef void cpdef_method(self):
        # v D402
        """cpdef_method(). Toggle the gizmo."""
        pass

    def def_method(self):
        # v D402
        """def_method(). Toggle the gizmo."""
        pass
