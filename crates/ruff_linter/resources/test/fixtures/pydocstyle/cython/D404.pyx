"""Module docstring."""


def python_baseline():
    """This function does something."""  # D404
    pass


cdef void cdef_func():
    """This function does something."""  # D404
    pass


cpdef void cpdef_func():
    """This function does something."""  # D404
    pass


cdef class MyClass:
    cdef void cdef_method(self):
        """This method does something."""  # D404
        pass

    def def_method(self):
        """This method does something."""  # D404
        pass

    cpdef void cpdef_method(self):
        """This method does something."""  # D404
        pass


# Negative case: does not start with "This"
def negative_case():
    """Does something useful."""
    pass
