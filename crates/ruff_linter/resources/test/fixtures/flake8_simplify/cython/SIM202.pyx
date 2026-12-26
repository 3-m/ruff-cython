# SIM202: negate-not-equal-op

# Python case - should trigger
def test1():
    a = 1
    b = 2
    result = not a != b  # SIM202

# Python case - correct usage - should not trigger
def test2():
    a = 1
    b = 2
    result = a == b

# cdef function
cdef void cdef_func():
    a = 1
    b = 2
    result = not a != b  # SIM202

# cpdef function
cpdef void cpdef_func():
    a = 1
    b = 2
    result = not a != b  # SIM202

# cdef class with methods
cdef class Checker:
    def def_method(self):
        a = 1
        b = 2
        result = not a != b  # SIM202
    
    cdef void cdef_method(self):
        cdef int a = 1
        cdef int b = 2
        result = not a != b  # SIM202
    
    cpdef void cpdef_method(self):
        a = 1
        b = 2
        result = not a != b  # SIM202
