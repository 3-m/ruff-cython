"""Module docstring."""


def python_baseline():
    """lowercase summary."""  # D403
    pass


cdef void cdef_func():
    """lowercase summary."""  # D403
    pass


cpdef void cpdef_func():
    """lowercase summary."""  # D403
    pass


cdef class MyClass:
    cdef void cdef_method(self):
        """lowercase summary."""  # D403
        pass

    def def_method(self):
        """lowercase summary."""  # D403
        pass

    cpdef void cpdef_method(self):
        """lowercase summary."""  # D403
        pass


# Negative case: capitalized first word
def negative_case():
    """Capitalized summary."""
    pass
