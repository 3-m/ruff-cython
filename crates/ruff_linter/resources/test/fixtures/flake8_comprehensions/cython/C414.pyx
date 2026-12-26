# C414: unnecessary double cast or process

# Python baseline
x = [1, 2, 3]
result1 = list(list(x))  # C414
result2 = set(set(x))  # C414

# cdef function
cdef void cdef_c414():
    cdef list x = [1, 2, 3]
    result1 = list(list(x))  # C414
    result2 = set(set(x))  # C414

# cpdef function
cpdef void cpdef_c414():
    x = [1, 2, 3]
    result = list(list(x))  # C414

# cdef class
cdef class C414Class:
    def py_method(self):
        x = [1, 2, 3]
        return list(list(x))  # C414
    
    cdef cdef_method(self):
        x = [1, 2, 3]
        return set(set(x))  # C414
    
    cpdef cpdef_method(self):
        x = [1, 2, 3]
        return list(list(x))  # C414

# Negative case - should not report
result3 = list(x)
result4 = set(x)
