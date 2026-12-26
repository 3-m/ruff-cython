# D205: missing blank line after summary
def func1():  # v D205
    """Summary.
    Description without blank line."""
    pass

def func2():
    """Summary.

    Description with blank line."""
    pass

cdef int cdef_func():  # v D205
    """Summary.
    Description without blank line."""
    return 0

cdef int cdef_func2():
    """Summary.

    Description with blank line."""
    return 0

cpdef int cpdef_func():  # v D205
    """Summary.
    Description without blank line."""
    return 0

cpdef int cpdef_func2():
    """Summary.

    Description with blank line."""
    return 0

cdef class CythonClass:
    def method1(self):  # v D205
        """Summary.
        Description without blank line."""
        pass

    def method2(self):
        """Summary.

        Description with blank line."""
        pass
