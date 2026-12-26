# D214: overindented-section

def python_function(x):
    """Summary.

        Args
        ----
            x: The value.
    """  # ^3 D214


cdef void cdef_func(int x):
    """Summary.

        Args
        ----
            x: The value.
    """  # ^3 D214
    pass


cpdef int cpdef_function(int x):
    """Summary.

        Args
        ----
            x: The value.
    """  # ^3 D214
    return x


cdef class CythonClass:
    def def_method(self, int x):
        """Summary.

            Args
            ----
                x: The value.
        """  # ^3 D214
        pass

    cdef void cdef_method(self, int x):
        """Summary.

            Args
            ----
                x: The value.
        """  # ^3 D214
        pass

    cpdef void cpdef_method(self, int x):
        """Summary.

            Args
            ----
                x: The value.
        """  # ^3 D214
        pass
