# C410: unnecessary literal within list call

# Python baseline
result = list([1, 2, 3])  # C410

# cdef function
cdef void cdef_c410():
    result = list([1, 2, 3])  # C410

# cpdef function
cpdef void cpdef_c410():
    result = list([1, 2, 3])  # C410

# cdef class
cdef class C410Class:
    def py_method(self):
        return list([1, 2, 3])  # C410
    
    cdef cdef_method(self):
        return list([1, 2, 3])  # C410
    
    cpdef cpdef_method(self):
        return list([1, 2, 3])  # C410

# Negative case - should not report
result2 = [1, 2, 3]
