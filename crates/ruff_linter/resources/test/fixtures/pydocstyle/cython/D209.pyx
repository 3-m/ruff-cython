# D209: new line after last paragraph

# Python baseline - should report
def func1():
    # v D209
    """Summary.

    Paragraph."""
    pass

# OK - closing quotes on new line
def func2():
    """Summary.

    Paragraph.
    """
    pass

# Negative - single line docstring
def func3():
    """Single line."""
    pass

# cdef - closing quotes not on new line
cdef void cdef_func1():
    # v D209
    """Summary.

    Paragraph."""
    pass

# cdef - OK
cdef void cdef_func2():
    """Summary.

    Paragraph.
    """
    pass

# cpdef - closing quotes not on new line
cpdef void cpdef_func1():
    # v D209
    """Summary.

    Paragraph."""
    pass

# cpdef - OK
cpdef void cpdef_func2():
    """Summary.

    Paragraph.
    """
    pass

# cdef class with methods
cdef class MyClass:
    # v D209
    """Class summary.

    Class paragraph."""

    # cdef method - closing quotes not on new line
    cdef void cdef_method(self):
        # v D209
        """Method summary.

        Method paragraph."""
        pass

    # cpdef method - closing quotes not on new line
    cpdef void cpdef_method(self):
        # v D209
        """Method summary.

        Method paragraph."""
        pass

    # def method - closing quotes not on new line
    def def_method(self):
        # v D209
        """Method summary.

        Method paragraph."""
        pass
