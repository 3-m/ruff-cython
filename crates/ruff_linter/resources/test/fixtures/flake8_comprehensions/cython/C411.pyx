# C411: unnecessary list call

# Python baseline
x = [1, 2, 3]
result = list([i for i in x])  # C411

# cdef function
cdef void cdef_c411():
    cdef list x = [1, 2, 3]
    result = list([i for i in x])  # C411

# cpdef function
cpdef void cpdef_c411():
    x = [1, 2, 3]
    result = list([i for i in x])  # C411

# cdef class
cdef class C411Class:
    def py_method(self):
        x = [1, 2, 3]
        return list([i for i in x])  # C411
    
    cdef cdef_method(self):
        x = [1, 2, 3]
        return list([i for i in x])  # C411
    
    cpdef cpdef_method(self):
        x = [1, 2, 3]
        return list([i for i in x])  # C411

# Negative case - should not report
result2 = [i for i in x]
