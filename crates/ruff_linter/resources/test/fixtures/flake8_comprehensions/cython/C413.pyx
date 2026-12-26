# C413: unnecessary call around sorted

# Python baseline
x = [3, 2, 1]
result1 = list(sorted(x))  # C413
result2 = tuple(sorted(x))

# cdef function
cdef void cdef_c413():
    cdef list x = [3, 2, 1]
    result1 = list(sorted(x))  # C413
    result2 = tuple(sorted(x))

# cpdef function
cpdef void cpdef_c413():
    x = [3, 2, 1]
    result = list(sorted(x))  # C413

# cdef class
cdef class C413Class:
    def py_method(self):
        x = [3, 2, 1]
        return list(sorted(x))  # C413
    
    cdef cdef_method(self):
        x = [3, 2, 1]
        return list(sorted(x))  # C413
    
    cpdef cpdef_method(self):
        x = [3, 2, 1]
        return list(sorted(x))  # C413

# Negative case - should not report
result3 = sorted(x)
