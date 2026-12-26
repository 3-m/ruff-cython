# W291: trailing-whitespace
x = 1  # W291   
y = 1

# cdef function
cdef f_cdef():  # W291: cdef function
    cdef int a = 1  # W291   
    return a

# cpdef function
cpdef f_cpdef():  # W291: cpdef function
    cdef int b = 2  # W291   
    return b

# cdef class with trailing whitespace
cdef class C:  # W291: cdef class
    cdef int x  # W291   
    
    def py_method(self):
        return self.x  # W291   
    
    cdef c_method(self):
        return self.x  # W291   
