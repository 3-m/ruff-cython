# C404: unnecessary list comprehension for dict

# Python baseline
keys = [1, 2, 3]
result = dict([(k, k*2) for k in keys])  # C404

# cdef function
cdef void cdef_c404():
    cdef list keys = [1, 2, 3]
    result = dict([(k, k*2) for k in keys])  # C404

# cpdef function
cpdef void cpdef_c404():
    keys = [1, 2, 3]
    result = dict([(k, k*2) for k in keys])  # C404

# cdef class
cdef class C404Class:
    def py_method(self):
        keys = [1, 2, 3]
        return dict([(k, k*2) for k in keys])  # C404
    
    cdef cdef_method(self):
        keys = [1, 2, 3]
        return dict([(k, k*2) for k in keys])  # C404
    
    cpdef cpdef_method(self):
        keys = [1, 2, 3]
        return dict([(k, k*2) for k in keys])  # C404

# Negative case - should not report
result2 = {k: k*2 for k in keys}
