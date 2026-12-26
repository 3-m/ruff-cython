# D407: missing-dashed-underline-after-section

def python_func():
    """Summary.

    Returns

    Some value.
    """  # ^3 D407


cdef int cdef_func():
    """Summary.

    Returns

    Some value.
    """  # ^3 D407
    return 0


cpdef int cpdef_func():
    """Summary.

    Returns

    Some value.
    """  # ^3 D407
    return 0


cdef class CythonClass:
    def def_method(self):
        """Summary.

        Returns

        Some value.
        """  # ^3 D407
        pass

    cdef void cdef_method(self):
        """Summary.

        Returns

        Some value.
        """  # ^3 D407
        pass

    cpdef void cpdef_method(self):
        """Summary.

        Returns

        Some value.
        """  # ^3 D407
        pass
