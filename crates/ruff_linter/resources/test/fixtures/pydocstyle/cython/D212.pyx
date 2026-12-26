# D212: multi-line-summary-first-line
def python_function():
    # v D212
    """
    Summary on the second line.

    Description.
    """
    pass


cdef void cdef_func():
    # v D212
    """
    Summary on the second line.

    Description.
    """
    pass


cpdef int cython_function():
    # v D212
    """
    Summary on the second line.

    Description.
    """
    return 0


cdef class CythonClass:
    # v D212
    """
    Summary on the second line.

    Description.
    """
    pass


def doctest_as_first_content_line():
    # v D212
    """
    >>> 1 + 1
    2
    """
    return 1


def doctest_prompt_like_text():
    # v D212
    """
    >>>and
    """
