# D414: empty-docstring-section

# Python case
def python_func():
    """Summary.

    Returns
    -------

    """  # ^3 D414


# Cython cdef
cdef int cdef_func():
    """Summary.

    Returns
    -------

    """  # ^3 D414


# Cython cpdef
cpdef int cpdef_func():
    """Summary.

    Returns
    -------

    """  # ^3 D414


# Cython cdef class
cdef class CythonClass:
    def method(self):
        """Summary.

        Returns
        -------

        """  # ^3 D414


# Negative case - correct format
def correct_func():
    """Summary.

    Returns
    -------
    A value.
    """
