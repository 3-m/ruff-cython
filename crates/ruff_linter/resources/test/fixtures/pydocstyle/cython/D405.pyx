# D405: non-capitalized-section-name

def python_func():
    """Summary.

    args:
        x: value.
    """  # ^2 D405


cdef int cdef_func():
    """Summary.

    args:
        x: value.
    """  # ^2 D405
    return 0


cpdef int cpdef_func():
    """Summary.

    args:
        x: value.
    """  # ^2 D405
    return 0


cdef class CythonClass:
    def def_method(self):
        """Summary.

        args:
            x: value.
        """  # ^2 D405
        pass

    cdef void cdef_method(self):
        """Summary.

        args:
            x: value.
        """  # ^2 D405
        pass

    cpdef void cpdef_method(self):
        """Summary.

        args:
            x: value.
        """  # ^2 D405
        pass


def doctest_output_is_not_a_section():
    """Summary.

    >>> print("return")
    return
    """
