# FURB163: redundant-log-base
# Simplify log(x, base) when base is e, 10, or 2

import math

# Python baseline - should fire
log_e = math.log(100, math.e)  # FURB163
log_10 = math.log(100, 10)  # FURB163
log_2 = math.log(100, 2)  # FURB163

# cdef function
cdef void cdef_log():
    result1 = math.log(50, math.e)  # FURB163
    result2 = math.log(50, 10)  # FURB163
    result3 = math.log(50, 2)  # FURB163

# cpdef function
cpdef double cpdef_log(double x):
    return math.log(x, math.e)  # FURB163

# cdef class with methods
cdef class LogCalculator:
    def def_method(self):
        return math.log(75, 10)  # FURB163
    
    cdef double cdef_method(self, double x):
        return math.log(x, 2)  # FURB163
    
    cpdef double cpdef_method(self, double x):
        return math.log(x, 10)  # FURB163

# Negative case - should not fire
correct = math.log(100)
ok = math.log(8, 3)
