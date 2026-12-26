# E721: type-comparison

# Python baseline
x, y = 1, 2
if type(x) == type(y):  # E721
    pass

# Negative case
if type(x) is type(y):
    pass

# cdef function
cdef f_cdef():  # E721: cdef function
    cdef int a = 1
    cdef int b = 2
    if type(a) == type(b):  # E721
        pass

# cpdef function
cpdef f_cpdef():  # E721: cpdef function
    cdef int a = 1
    cdef int b = 2
    if type(a) == type(b):  # E721
        pass

# cdef class with methods
cdef class C:  # E721: cdef class
    cdef int x
    
    cdef c_method(self):
        if type(self.x) == int:  # E721
            pass
    
    cpdef cp_method(self):
        if type(self.x) == int:  # E721
            pass
    
    def py_method(self):
        if type(self.x) == int:  # E721
            pass
