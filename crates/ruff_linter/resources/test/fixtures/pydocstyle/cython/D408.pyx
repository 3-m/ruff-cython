# D408: missing-section-underline-after-name

def python_func():
    """Summary.

    Returns

    -------
    Some value.
    """  # ^2 D408


cdef int cdef_func():
    """Summary.

    Returns

    -------
    Some value.
    """  # ^2 D408
    return 0


cpdef int cpdef_func():
    """Summary.

    Returns

    -------
    Some value.
    """  # ^2 D408
    return 0


cdef class CythonClass:
    def def_method(self):
        """Summary.

        Returns

        -------
        Some value.
        """  # ^2 D408
        pass

    cdef void cdef_method(self):
        """Summary.

        Returns

        -------
        Some value.
        """  # ^2 D408
        pass

    cpdef void cpdef_method(self):
        """Summary.

        Returns

        -------
        Some value.
        """  # ^2 D408
        pass
