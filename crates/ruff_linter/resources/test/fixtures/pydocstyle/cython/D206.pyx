# D206: docstring-tab-indentation

def python_function():  # v D206
    """Summary.

	Tab-indented line.
    """
    pass


cdef int cdef_function():  # v D206
    """Summary.

	Tab-indented line.
    """
    return 0


cpdef int cpdef_function():  # v D206
    """Summary.

	Tab-indented line.
    """
    return 0


cdef class CythonClass:
    def def_method(self):  # v D206
        """Summary.

	Tab-indented line.
        """
        pass

    cdef void cdef_method(self):  # v D206
        """Summary.

	Tab-indented line.
        """
        pass

    cpdef void cpdef_method(self):  # v D206
        """Summary.

	Tab-indented line.
        """
        pass
