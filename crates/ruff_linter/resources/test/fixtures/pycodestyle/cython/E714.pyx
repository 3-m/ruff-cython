# E714: not-is-test

# Python baseline
x, y = 1, 2
if not x is y:  # E714
    pass

# Negative case
if x is not y:
    pass

# cdef function
cdef f_cdef():  # E714: cdef function
    cdef int a = 1
    cdef int b = 2
    if not a is b:  # E714
        pass

# cpdef function
cpdef f_cpdef():  # E714: cpdef function
    cdef int a = 1
    cdef int b = 2
    if not a is b:  # E714
        pass

# cdef class with methods
cdef class C:  # E714: cdef class
    cdef int x
    
    cdef c_method(self):
        if not self.x is None:  # E714
            pass
    
    cpdef cp_method(self):
        if not self.x is None:  # E714
            pass
    
    def py_method(self):
        if not self.x is None:  # E714
            pass
