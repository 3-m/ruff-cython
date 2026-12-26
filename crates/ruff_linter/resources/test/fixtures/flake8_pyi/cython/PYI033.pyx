# PYI033: legacy-type-comment
# Python baseline - reported
def func(x):  # type: (int) -> str  # PYI033
    return str(x)

# cdef function - no type comment, so no report (negative)
cdef void cdef_func(int x):
    pass

# cpdef function - no type comment, so no report (negative)
cpdef void cpdef_func(int x):
    pass

# cdef class - reported
cdef class CdefClass:
    x = 5  # type: int  # PYI033

# Module-level - reported
y = 5  # type: int  # PYI033
