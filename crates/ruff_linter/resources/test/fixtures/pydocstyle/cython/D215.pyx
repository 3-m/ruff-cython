# D215: overindented-section-underline

def python_function(x):
    """Summary.

    Args:
        ----
        x: The value.
    """  # ^2 D215


cdef void cdef_func(int x):
    """Summary.

    Args:
        ----
        x: The value.
    """  # ^2 D215
    pass


cpdef int cpdef_function(int x):
    """Summary.

    Args:
        ----
        x: The value.
    """  # ^2 D215
    return x


cdef class CythonClass:
    def def_method(self, int x):
        """Summary.

        Args:
            ----
            x: The value.
        """  # ^2 D215
        pass

    cdef void cdef_method(self, int x):
        """Summary.

        Args:
            ----
            x: The value.
        """  # ^2 D215
        pass

    cpdef void cpdef_method(self, int x):
        """Summary.

        Args:
            ----
            x: The value.
        """  # ^2 D215
        pass
