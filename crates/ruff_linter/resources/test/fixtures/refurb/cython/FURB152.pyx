# FURB152: math-constant

# Python baseline
def pi_calc():
    r = 1.0
    A = 3.14 * r ** 2  # FURB152
    C = 6.28 * r  # FURB152
    e = 2.71  # FURB152
    return A, C, e

# cdef function
cdef double compute_pi_cdef():
    radius = 2.0
    area = 3.14 * radius ** 2  # FURB152
    return area

# cpdef function
cpdef double compute_pi_cpdef():
    radius = 2.0
    area = 3.14 * radius ** 2  # FURB152
    return area

# cdef class
cdef class MathCalc:
    cpdef double get_pi_area(self, double radius):
        area = 3.14 * radius ** 2  # FURB152
        return area

# Exception values are compile-time constants, not runtime expressions.
cdef float exception_value() except 3.14:
    return 0

cdef float exception_value_e() except 2.71:
    return 0

cdef float exception_value_tau() except 6.28:
    return 0
