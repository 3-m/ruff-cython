# D420: incorrect-section-order (numpy style)

# Python baseline
def python_func():
    """Summary.

    Returns
    -------
    A value.

    Parameters
    ----------
    None.
    """  # ^3 D420


# Cython cdef
cdef int cdef_func():
    """Summary.

    Returns
    -------
    A value.

    Parameters
    ----------
    None.
    """  # ^3 D420


# Cython cpdef
cpdef int cpdef_func():
    """Summary.

    Returns
    -------
    A value.

    Parameters
    ----------
    None.
    """  # ^3 D420


# Cython cdef class
cdef class CythonClass:
    def method(self):
        """Summary.

        Returns
        -------
        A value.

        Parameters
        ----------
        None.
        """  # ^3 D420


# Negative case
def negative():
    """Summary.

    Parameters
    ----------
    x : int
        Description.

    Returns
    -------
    int
    """
    pass
