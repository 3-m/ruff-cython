# Test PLW0177: nan-comparison

import math

# Plain Python: comparing to NaN with == (always false)
x = float('nan')
if x == math.nan:  # PLW0177
    pass

# Cython cdef
cdef check_nan():
    cdef double y = float('nan')
    if y != math.nan:  # PLW0177
        pass

# Cython cpdef
cpdef check_nan_cpdef():
    z = float('nan')
    if z == float('nan'):  # PLW0177
        pass

# Cython cdef class
cdef class NanChecker:
    def check(self):
        val = float('nan')
        if val == math.nan:  # PLW0177
            return True

# Valid comparison with regular numbers
def valid_check():
    val = 5.0
    if val == 5.0:  # OK: not NaN comparison
        pass
