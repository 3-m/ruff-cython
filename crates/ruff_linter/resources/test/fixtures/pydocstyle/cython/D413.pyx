# D413: missing-blank-line-after-last-section

# Python baseline - this should trigger D413 (no blank line after last section)
def python_bad():
    """Summary.

    Returns
    -------
    A value.
    """  # ^3 D413


# Python baseline - correct format
def python_good():
    """Summary.

    Returns
    -------
    A value.

    """


# Cython cdef - should trigger D413
cdef int cdef_bad():
    """Summary.

    Returns
    -------
    A value.
    """  # ^3 D413


# Cython cpdef - should trigger D413
cpdef int cpdef_bad():
    """Summary.

    Returns
    -------
    A value.
    """  # ^3 D413


# Cython cdef class - method should trigger D413
cdef class CythonClass:
    def method_bad(self):
        """Summary.

        Returns
        -------
        A value.
        """  # ^3 D413
    
    def method_good(self):
        """Summary.

        Returns
        -------
        A value.

        """


# Negative case - correct format
def correct_func():
    """Summary.

    Returns
    -------
    A value.

    """
