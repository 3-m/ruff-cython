# C409: unnecessary literal within tuple call

# Python baseline
result = tuple([1, 2, 3])  # C409

# cdef function
cdef void cdef_c409():
    result = tuple([1, 2, 3])  # C409

# cpdef function
cpdef void cpdef_c409():
    result = tuple([1, 2, 3])  # C409

# cdef class
cdef class C409Class:
    def py_method(self):
        return tuple([1, 2, 3])  # C409
    
    cdef cdef_method(self):
        return tuple([1, 2, 3])  # C409
    
    cpdef cpdef_method(self):
        return tuple([1, 2, 3])  # C409

# Negative case - should not report
result2 = (1, 2, 3)
