# W293: blank-line-with-whitespace

# Python baseline
if True:
    x = 1
    
    # ^ W293
    y = 1

# Negative case
if True:
    z = 1

    w = 2

# cdef function
cdef f_cdef():  # W293: cdef function
    cdef int a = 1
    
    # ^ W293
    return a

# cpdef function
cpdef f_cpdef():  # W293: cpdef function
    cdef int b = 2
    
    # ^ W293
    return b

# cdef class
cdef class C:  # W293: cdef class
    cdef int x
    
    # ^ W293
    def py_method(self):
        return self.x
    
    # ^ W293
    cdef c_method(self):
        return self.x
