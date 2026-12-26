# D207: under-indentation
def func1():
    # v3 D207
    """Summary.

Description line under-indented.

    """
    pass

def func2():
    """Summary.

    Description properly indented.

    """
    pass


# Cython constructs - gap violations not reported
cdef void cdef_func():
    # v3 D207
    """Summary.

  Under-indented.

    """

cpdef void cpdef_func():
    # v3 D207
    """Summary.

  Under-indented.

    """

cdef class CdefClass:
    # v3 D207
    """Summary.

  Under-indented.

    """


def doctest_with_underindented_description():
    # v4 D207
    """
    Summary.

Description outside the doctest.

    >>> 1 + 1
        2
    """
