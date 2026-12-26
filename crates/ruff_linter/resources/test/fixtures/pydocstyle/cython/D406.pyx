# D406: missing-newline-after-section-name

def python_func():
    """Summary.

    Returns:
    --------
    Some value.
    """  # ^3 D406


cdef int cdef_func():
    """Summary.

    Returns:
    --------
    Some value.
    """  # ^3 D406
    return 0


cpdef int cpdef_func():
    """Summary.

    Returns:
    --------
    Some value.
    """  # ^3 D406
    return 0


cdef class CythonClass:
    def def_method(self):
        """Summary.

        Returns:
        --------
        Some value.
        """  # ^3 D406
        pass

    cdef void cdef_method(self):
        """Summary.

        Returns:
        --------
        Some value.
        """  # ^3 D406
        pass

    cpdef void cpdef_method(self):
        """Summary.

        Returns:
        --------
        Some value.
        """  # ^3 D406
        pass
