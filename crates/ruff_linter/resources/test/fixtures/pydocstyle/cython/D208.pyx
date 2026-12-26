# D208: over-indentation

# Python baseline - should report
# v4 D208
def func1():
    """Summary.

       Over-indented description line.

    """
    pass

# OK - properly indented
def func2():
    """Summary.

    Properly indented description.

    """
    pass

# Negative - no docstring issue
def func3():
    """Summary."""
    pass

# cdef - over-indentation
# v4 D208
cdef void cdef_func1():
    """Summary.

       Over-indented description line.

    """
    pass

# cdef - OK
cdef void cdef_func2():
    """Summary.

    Properly indented description.

    """
    pass

# cpdef - over-indentation
# v4 D208
cpdef void cpdef_func1():
    """Summary.

       Over-indented description line.

    """
    pass

# cpdef - OK
cpdef void cpdef_func2():
    """Summary.

    Properly indented description.

    """
    pass

# cdef class with methods
# v4 D208
cdef class MyClass:
    """Class summary.

       Over-indented description.

    """

    # cdef method - over-indented
    # v4 D208
    cdef void cdef_method(self):
        """Method summary.

           Over-indented description.

        """
        pass

    # cpdef method - over-indented
    # v4 D208
    cpdef void cpdef_method(self):
        """Method summary.

           Over-indented description.

        """
        pass

    # def method - over-indented
    # v4 D208
    def def_method(self):
        """Method summary.

           Over-indented description.

        """
        pass


def doctest_with_overindented_description():
    # v3 D208
    """Summary.

       Description outside the doctest.

    >>> 1 + 1
        2
    """
