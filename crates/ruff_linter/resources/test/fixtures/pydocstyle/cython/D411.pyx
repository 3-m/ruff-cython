# D411: no-blank-line-before-section

# Python case
def python_func():
    """Summary.

    Returns
    -------
    A value.
    Yields
    ------
    A generator value.

    """  # ^4 D411


# Cython cdef
cdef int cdef_func():
    """Summary.

    Returns
    -------
    A value.
    Yields
    ------
    A generator value.

    """  # ^4 D411


# Cython cpdef
cpdef object cpdef_func():
    """Summary.

    Returns
    -------
    A value.
    Yields
    ------
    A generator value.

    """  # ^4 D411


# Cython cdef class
cdef class CythonClass:
    def method(self):
        """Summary.

        Returns
        -------
        A value.
        Yields
        ------
        A generator value.

        """  # ^4 D411


# Negative case - correct format
def correct_func():
    """Summary.

    Returns
    -------
    A value.

    Yields
    ------
    A generator value.
    """


def doctest_output_is_not_a_section():
    """Summary.

    >>> print("return")
    return
    """
