# FURB110: if-exp-instead-of-or-operator

# Python case: ternary if expr that can be or
def check():
    x = 1
    y = 2
    z = x if x else y  # FURB110
    return z

# Cython cdef case
cdef process_cdef():
    cdef int x = 1
    cdef int y = 2
    cdef int z = x if x else y  # FURB110
    return z

# Cython cpdef case
cpdef process():
    x = 1
    y = 2
    z = x if x else y  # FURB110
    return z

# Cython cdef class case
cdef class OrCheck:
    def check_values(self):
        x = 1
        y = 2
        z = x if x else y  # FURB110
        return z
