# Too many boolean expressions - default is 5
def check_many_conditions(a, b, c, d, e, f, g):
    if a and b and c and d and e and f and g:  # PLR0916
        pass

# Cython cdef version
cdef bint check_cdef_conditions(bint a, bint b, bint c, bint d, bint e, bint f, bint g):
    if a and b and c and d and e and f and g:  # PLR0916
        return True
    return False

# Cython cpdef version
cpdef bint check_many_conditions_cpdef(bint a, bint b, bint c, bint d, bint e, bint f, bint g):
    if a and b and c and d and e and f and g:  # PLR0916
        return True
    return False

# Cython: cdef class
cdef class BoolChecker:
    cpdef bint check_method(self, bint a, bint b, bint c, bint d, bint e, bint f, bint g):
        if a and b and c and d and e and f and g:  # PLR0916
            return True
        return False
