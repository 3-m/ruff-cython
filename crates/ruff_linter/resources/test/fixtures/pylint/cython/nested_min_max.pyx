# Test: PLW3301 - nested-min-max
# Python error: nested min/max calls

# Python: nested min
result = min(1, min(2, 3))  # PLW3301

# Python: nested max
result2 = max(1, max(2, 3))  # PLW3301

# Cython: nested min/max in cdef function
cdef int nested_min_cdef():
    return min(1, min(2, 3))  # PLW3301

# Cython: nested calls with C-typed values
cdef int a = 10
cdef int b = 20
result3 = min(a, min(b, 30))  # PLW3301

# Cython: nested max in cpdef
cpdef int nested_max_cpdef():
    return max(1, max(2, 3))  # PLW3301

# Cython: cdef class method
cdef class MinMaxUser:
    def use_nested_def(self):
        return min(1, min(2, 3))  # PLW3301
    
    cpdef int use_nested_cpdef(self):
        return max(1, max(2, 3))  # PLW3301

# OK: single min/max
result4 = min(1, 2, 3)
result5 = max(1, 2, 3)

# OK: Cython non-nested
cdef int ok_min():
    return min(1, 2, 3)
