# Repeated equality comparison - multiple values
x = 1
if x == 1 or x == 2:  # PLR1714
    pass

# Cython version
cdef bint check_repeated(int x):
    return x == 1 or x == 2  # PLR1714

# Cython cpdef version
cpdef bint check_repeated_cpdef(int x):
    return x == 1 or x == 2  # PLR1714

# Cython cdef class
cdef class ValueChecker:
    def check_values(self, int x):
        if x == 1 or x == 2:  # PLR1714
            return True
        return False

# Cdef function repeated
cdef check_in_cdef(int val):
    if val == 5 or val == 10:  # PLR1714
        pass

# Cpdef function repeated
cpdef check_in_cpdef(int val):
    if val == 3 or val == 6:  # PLR1714
        pass

# Cdef class method
cdef class RepeatedClass:
    def check(self, int n):
        return n == 7 or n == 14  # PLR1714


# Fused type comparisons select specializations; membership tests are not valid.
ctypedef fused real:
    float
    double


cdef double fused_comparison(real value):
    if real == float or real == double:
        return value
    if float == real or double == real:
        return value
    if real != float and real != double:
        return 0
    return value


import cython as cy

number = cy.fused_type(cy.int, cy.double)


def pure_fused_comparison(value: number):
    return number == cy.int or number == cy.double


def python_type_comparison(value):
    return value == float or value == int  # PLR1714


# Imported C entities may be fused types declared in a separate `.pxd`; do not rewrite them.
from libc.stdint cimport int32_t

if int32_t == 1 or int32_t == 2:
    pass


from dtypes cimport numeric_t

if numeric_t == 1 or numeric_t == 2:
    pass


def shadowed_numeric(numeric_t):
    if numeric_t == 1 or numeric_t == 2:  # PLR1714
        pass


cimport dtypes as dtype_module

if dtype_module.numeric_t == 1 or dtype_module.numeric_t == 2:
    pass
