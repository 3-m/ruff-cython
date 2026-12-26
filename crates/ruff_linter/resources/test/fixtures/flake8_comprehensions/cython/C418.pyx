# C418: unnecessary literal within dict call

# Python baseline
result1 = dict({})  # C418
result2 = dict({"a": 1})  # C418

# cdef function
cdef void cdef_c418():
    result1 = dict({})  # C418
    result2 = dict({"x": 1, "y": 2})  # C418

# cpdef function
cpdef void cpdef_c418():
    result = dict({"a": 1})  # C418

# cdef class
cdef class C418Class:
    def py_method(self):
        return dict({})  # C418
    
    cdef cdef_method(self):
        return dict({"x": 1})  # C418
    
    cpdef cpdef_method(self):
        return dict({"a": 1})  # C418

# Negative case - should not report
result3 = {}
