# Magic number comparison
x = 10
if x > 5:  # PLR2004
    pass

# Cython version
cdef bint check_magic(int x):
    return x > 5  # PLR2004

# Cython cpdef version
cpdef bint check_magic_cpdef(int x):
    return x > 5  # PLR2004

# Cython cdef class
cdef class MagicChecker:
    def check(self, int x):
        if x > 5:  # PLR2004
            return True
        return False

# Cdef function magic number
cdef check_in_cdef(int val):
    if val > 10:  # PLR2004
        pass

# Cpdef magic check
cpdef check_in_cpdef(int val):
    if val == 42:  # PLR2004
        pass

# Cdef class method
cdef class MagicClass:
    def check_magic(self, int n):
        return n > 100  # PLR2004
