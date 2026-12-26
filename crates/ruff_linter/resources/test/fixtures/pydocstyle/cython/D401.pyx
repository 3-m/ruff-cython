"""Module docstring."""

def python_baseline():
    """Returns the sum."""  # D401
    pass


cdef void cdef_func():
    """Returns the sum."""  # D401
    pass


cpdef void cpdef_func():
    """Returns the sum."""  # D401
    pass


cdef class MyClass:
    cdef void cdef_method(self):
        """Returns the sum."""  # D401
        pass

    def def_method(self):
        """Returns the sum."""  # D401
        pass

    cpdef void cpdef_method(self):
        """Returns the sum."""  # D401
        pass


# Negative case: imperative mood
def negative_case():
    """Return the sum."""
    pass
