# D210: surrounding whitespace

# Python baseline - should report
def func1():
    """ Summary with surrounding spaces. """  # D210
    pass

# OK - no surrounding whitespace
def func2():
    """Summary without surrounding spaces."""
    pass

# Negative - single line without issues
def func3():
    """Clean summary."""
    pass

# cdef - with surrounding whitespace
cdef void cdef_func1():
    """ Summary with surrounding spaces. """  # D210
    pass

# cdef - OK
cdef void cdef_func2():
    """Summary without surrounding spaces."""
    pass

# cpdef - with surrounding whitespace
cpdef void cpdef_func1():
    """ Summary with surrounding spaces. """  # D210
    pass

# cpdef - OK
cpdef void cpdef_func2():
    """Summary without surrounding spaces."""
    pass

# cdef class with methods
cdef class MyClass:
    """ Class summary with spaces. """  # D210

    # cdef method - with surrounding whitespace
    cdef void cdef_method(self):
        """ Method summary with spaces. """  # D210
        pass

    # cpdef method - with surrounding whitespace
    cpdef void cpdef_method(self):
        """ Method summary with spaces. """  # D210
        pass

    # def method - with surrounding whitespace
    def def_method(self):
        """ Method summary with spaces. """  # D210
        pass
