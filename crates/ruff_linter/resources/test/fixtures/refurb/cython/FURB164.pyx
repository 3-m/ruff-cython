# FURB164: unnecessary-from-float
from decimal import Decimal
from fractions import Fraction

# Python baseline
def python_function():
    return Decimal.from_float(4.2)  # FURB164

# cdef function
cdef object c_function():
    return Decimal.from_float(1.5)  # FURB164

# cpdef function
cpdef object cython_function():
    return Fraction.from_float(0.5)  # FURB164

# cdef class
cdef class FractionCalc:
    def get_fraction(self):
        return Fraction.from_float(2.5)  # FURB164

