"""Module docstring."""


def python_baseline():
    '''Uses triple single quotes.'''  # D300
    pass


cdef void cdef_func():
    '''Uses triple single quotes.'''  # D300
    pass


cpdef void cpdef_func():
    '''Uses triple single quotes.'''  # D300
    pass


cdef class MyClass:
    cdef void cdef_method(self):
        '''Uses triple single quotes.'''  # D300
        pass

    def def_method(self):
        '''Uses triple single quotes.'''  # D300
        pass

    cpdef void cpdef_method(self):
        '''Uses triple single quotes.'''  # D300
        pass


# Negative case: triple double quotes
def negative_case():
    """Uses triple double quotes."""
    pass
