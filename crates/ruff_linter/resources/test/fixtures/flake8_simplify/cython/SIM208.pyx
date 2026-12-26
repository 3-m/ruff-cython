# SIM208: double-negation

# Python case - should trigger
def test1():
    a = True
    result = not (not a)  # SIM208

# Python case - correct usage - should not trigger
def test2():
    a = True
    result = a

# cdef function
cdef void cdef_func():
    a = True
    result = not (not a)  # SIM208

# cpdef function
cpdef void cpdef_func():
    a = True
    result = not (not a)  # SIM208

# cdef class with methods
cdef class DoubleChecker:
    def def_method(self):
        a = True
        result = not (not a)  # SIM208
    
    cdef void cdef_method(self):
        a = True
        result = not (not a)  # SIM208
    
    cpdef void cpdef_method(self):
        a = True
        result = not (not a)  # SIM208
