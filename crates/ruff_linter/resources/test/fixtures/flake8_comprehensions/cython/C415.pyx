# C415: unnecessary subscript reversal

# Python baseline
lst = [3, 2, 1]
result1 = set(lst[::-1])  # C415
result2 = sorted(lst[::-1])  # C415

# cdef function
cdef void cdef_c415():
    cdef list lst = [3, 2, 1]
    result1 = set(lst[::-1])  # C415
    result2 = sorted(lst[::-1])  # C415

# cpdef function
cpdef void cpdef_c415():
    lst = [3, 2, 1]
    result = set(lst[::-1])  # C415

# cdef class
cdef class C415Class:
    def py_method(self):
        lst = [3, 2, 1]
        return set(lst[::-1])  # C415
    
    cdef cdef_method(self):
        lst = [3, 2, 1]
        return sorted(lst[::-1])  # C415
    
    cpdef cpdef_method(self):
        lst = [3, 2, 1]
        return set(lst[::-1])  # C415

# Negative case - should not report
result3 = lst[::-1]
