# SIM211: if-expr-with-false-true

# Python case - should trigger
def test1():
    a = 1
    result = False if a else True  # SIM211

# Python case - correct usage - should not trigger
def test2():
    a = 1
    result = not a

# cdef function
cdef void cdef_func():
    cdef int a = 1
    result = False if a else True  # SIM211

# cpdef function
cpdef void cpdef_func():
    a = 1
    result = False if a else True  # SIM211

# cdef class with methods
cdef class IfExprChecker:
    def def_method(self):
        a = 1
        result = False if a else True  # SIM211
    
    cdef void cdef_method(self):
        cdef int a = 1
        result = False if a else True  # SIM211
    
    cpdef void cpdef_method(self):
        a = 1
        result = False if a else True  # SIM211
