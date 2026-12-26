# Python case (should trigger)
a = 1.0
b = 2.0
assert a == b

# Cython case with C floats
cdef double c = 1.0
cdef double d = 2.0
assert c == d

# Cython case: in cdef function
cdef void check_float(double x):
    assert x == 1.0  # RUF069


# Cpdef case with float comparison
cpdef void check_float_cpdef(double y):
    assert y == 2.5  # RUF069


# Cdef class with float comparison
cdef class FloatChecker:
    cdef double value
    
    def __init__(self, double v):
        self.value = v
    
    def check(self):
        assert self.value == 3.14  # RUF069
