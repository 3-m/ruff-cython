# C406: unnecessary literal dict

# Python baseline
result = dict(((1, 2), (3, 4)))  # C406

# cdef function
cdef void cdef_c406():
    result = dict(((1, 2), (3, 4)))  # C406

# cpdef function
cpdef void cpdef_c406():
    result = dict(((1, 2), (3, 4)))  # C406

# cdef class
cdef class C406Class:
    def py_method(self):
        return dict(((1, 2), (3, 4)))  # C406
    
    cdef cdef_method(self):
        return dict(((1, 2), (3, 4)))  # C406
    
    cpdef cpdef_method(self):
        return dict(((1, 2), (3, 4)))  # C406

# Negative case - should not report
result2 = {1: 2, 3: 4}
