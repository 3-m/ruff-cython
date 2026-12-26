"""Module docstring."""


def python_baseline():
    """Summary.
    Continuation on second line."""  # ^ D213
    pass


cdef void cdef_func():
    """Summary.
    Continuation on second line."""  # ^ D213
    pass


cpdef void cpdef_func():
    """Summary.
    Continuation on second line."""  # ^ D213
    pass


cdef class MyClass:
    cdef void cdef_method(self):
        """Summary.
        Continuation on second line."""  # ^ D213
        pass

    def def_method(self):
        """Summary.
        Continuation on second line."""  # ^ D213
        pass

    cpdef void cpdef_method(self):
        """Summary.
        Continuation on second line."""  # ^ D213
        pass


# Negative case: summary starts on second line (proper)
def negative_case():
    """
    Summary.

    Continuation on a later line.
    """
    pass


def doctest_as_first_content_line():
    """
    >>> 1 + 1
    2
    """
    return 1


def doctest_prompt_on_opening_line():
    # v D213
    """>>> 1 + 1
    2
    """
