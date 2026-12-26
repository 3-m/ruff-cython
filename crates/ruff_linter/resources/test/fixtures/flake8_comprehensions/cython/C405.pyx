# C405: unnecessary literal set

# Python baseline
result = set((1, 2, 3))  # C405

# cdef function
cdef void cdef_c405():
    result = set((1, 2, 3))  # C405

# cpdef function
cpdef void cpdef_c405():
    result = set((1, 2, 3))  # C405

# cdef class
cdef class C405Class:
    def py_method(self):
        return set((1, 2, 3))  # C405
    
    cdef cdef_method(self):
        return set((1, 2, 3))  # C405
    
    cpdef cpdef_method(self):
        return set((1, 2, 3))  # C405

# Negative case - should not report
result2 = {1, 2, 3}
