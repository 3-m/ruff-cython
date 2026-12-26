# C408: unnecessary collection call

# Python baseline
result1 = dict()  # C408
result2 = list()  # C408
result3 = tuple()  # C408

# cdef function
cdef void cdef_c408():
    result1 = dict()  # C408
    result2 = list()  # C408
    result3 = tuple()  # C408

# cpdef function
cpdef void cpdef_c408():
    result1 = dict()  # C408
    result2 = list()  # C408

# cdef class
cdef class C408Class:
    def py_method(self):
        return dict()  # C408
    
    cdef cdef_method(self):
        return list()  # C408
    
    cpdef cpdef_method(self):
        return tuple()  # C408

# Negative case - should not report
result4 = []
result5 = {}
