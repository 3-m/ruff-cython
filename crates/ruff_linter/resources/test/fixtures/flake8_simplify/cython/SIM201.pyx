# SIM201: negate-equal-op

# Python case - should trigger
def test1():
    a = 1
    b = 2
    result = not a == b  # SIM201

# Python case - correct usage - should not trigger
def test2():
    a = 1
    b = 2
    result = a != b

# Cython function - should trigger
def negate_equal():
    a = 1
    b = 2
    result = not a == b  # SIM201

# Cython cdef function with C types - should trigger
cdef check_c_types():
    cdef int a = 1
    cdef int b = 2
    result = not a == b  # SIM201

# Cython cpdef function - should trigger
cpdef check_cpdef():
    cdef int a = 1
    cdef int b = 2
    result = not a == b  # SIM201

# Cython cdef class - should trigger
cdef class Checker:
    def check(self):
        a = 1
        b = 2
        result = not a == b  # SIM201
    
    cdef check_cdef(self):
        cdef int a = 1
        cdef int b = 2
        result = not a == b  # SIM201
