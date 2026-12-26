# E741: ambiguous-variable-name

# Python baseline
l = 1  # E741

# Negative case
m = 1

# cdef function
cdef f_cdef():  # E741: cdef function
    cdef int l  # E741
    l = 1  # E741
    cdef int O  # E741
    O = 2  # E741

# cpdef function
cpdef f_cpdef():  # E741: cpdef function
    cdef int I  # E741
    I = 1  # E741
    cdef int l  # E741
    l = 2  # E741

# cdef class with fields and methods
cdef class C:  # E741: cdef class
    cdef int O  # E741
    
    def py_method(self):
        I = 1  # E741
        l = 2  # E741
        return I, l
    
    cdef c_method(self):
        cdef int l  # E741
        l = 1  # E741
