# D410: no-blank-line-after-section

def python_func():
    """Summary.

    Parameters
    ----------
    x : int
        Value.
    Returns
    -------
    int
        Result.
    """  # ^8 D410


cdef int cdef_func():
    """Summary.

    Parameters
    ----------
    x : int
        Value.
    Returns
    -------
    int
        Result.
    """  # ^8 D410
    return 0


cpdef int cpdef_func():
    """Summary.

    Parameters
    ----------
    x : int
        Value.
    Returns
    -------
    int
        Result.
    """  # ^8 D410
    return 0


cdef class CythonClass:
    def def_method(self):
        """Summary.

        Parameters
        ----------
        x : int
            Value.
        Returns
        -------
        int
            Result.
        """  # ^8 D410
        pass

    cdef void cdef_method(self):
        """Summary.

        Parameters
        ----------
        x : int
            Value.
        Returns
        -------
        int
            Result.
        """  # ^8 D410
        pass

    cpdef void cpdef_method(self):
        """Summary.

        Parameters
        ----------
        x : int
            Value.
        Returns
        -------
        int
            Result.
        """  # ^8 D410
        pass
