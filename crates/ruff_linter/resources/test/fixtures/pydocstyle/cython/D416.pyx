# D416: missing-section-name-colon

# Python case
def python_func():
    """Summary.

    Args
        x : int
            Description.

    """  # ^4 D416


# Cython cdef
cdef int cdef_func():
    """Summary.

    Args
        x : int
            Description.

    """  # ^4 D416


# Cython cpdef
cpdef int cpdef_func():
    """Summary.

    Args
        x : int
            Description.

    """  # ^4 D416


# Cython cdef class
cdef class CythonClass:
    def method(self):
        """Summary.

        Args
            x : int
                Description.

        """  # ^4 D416


# Negative case - correct format
def correct_func():
    """Summary.

    Args:
        x : int
            Description.
    """


def doctest_output_is_not_a_section():
    """Summary.

    >>> print("return")
    return
    """
