"""Module docstring."""


def python_baseline():
    """Docstring with \d escape."""  # D301
    pass


cdef void cdef_func():
    """Docstring with \d escape."""  # D301
    pass


cpdef void cpdef_func():
    """Docstring with \d escape."""  # D301
    pass


cdef class MyClass:
    cdef void cdef_method(self):
        """Docstring with \d escape."""  # D301
        pass

    def def_method(self):
        """Docstring with \d escape."""  # D301
        pass

    cpdef void cpdef_method(self):
        """Docstring with \d escape."""  # D301
        pass


# Negative case: no invalid escape sequence
def negative_case():
    r"""Docstring with raw \d escape."""
    pass
