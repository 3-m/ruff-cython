"""Module docstring"""  # D400


def python_baseline():
    """Summary without period"""  # D400
    pass


cdef void cdef_func():
    """Summary without period"""  # D400
    pass


cpdef void cpdef_func():
    """Summary without period"""  # D400
    pass


cdef class MyClass:
    cdef void cdef_method(self):
        """Summary without period"""  # D400
        pass

    def def_method(self):
        """Summary without period"""  # D400
        pass

    cpdef void cpdef_method(self):
        """Summary without period"""  # D400
        pass


# Negative case: has period
def negative_case():
    """Summary with period."""
    pass
