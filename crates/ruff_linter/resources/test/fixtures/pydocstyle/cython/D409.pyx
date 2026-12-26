# D409: mismatched-section-underline-length

def python_func():
    """Summary.

    Returns
    ----
    Some value.
    """  # ^2 D409


cdef int cdef_func():
    """Summary.

    Returns
    ----
    Some value.
    """  # ^2 D409
    return 0


cpdef int cpdef_func():
    """Summary.

    Returns
    ----
    Some value.
    """  # ^2 D409
    return 0


cdef class CythonClass:
    def def_method(self):
        """Summary.

        Returns
        ----
        Some value.
        """  # ^2 D409
        pass

    cdef void cdef_method(self):
        """Summary.

        Returns
        ----
        Some value.
        """  # ^2 D409
        pass

    cpdef void cpdef_method(self):
        """Summary.

        Returns
        ----
        Some value.
        """  # ^2 D409
        pass
