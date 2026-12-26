# Check membership in literal
x = 1
if x in [1, 2, 3]:  # PLR6201
    pass

# Better: use set or constant
if x in (1, 2, 3):  # PLR6201
    pass

# Cython version
cdef check_literal(int x):
    if x in [1, 2, 3]:  # PLR6201
        pass

# Cython cpdef
cpdef check_literal_cpdef(int x):
    if x in [1, 2, 3]:  # PLR6201
        pass

# Cython cdef class
cdef class LiteralMembershipChecker:
    def check(self, int x):
        if x in [1, 2, 3]:  # PLR6201
            return True
        return False

# Cdef function with literal
cdef check_in_cdef(int val):
    if val in [10, 20]:  # PLR6201
        pass

# Cpdef literal check
cpdef check_in_cpdef(int val):
    if val in [5, 15]:  # PLR6201
        pass

# Cdef class with tuple check
cdef class TupleChecker:
    def check_tuple(self, int n):
        if n in [7, 14, 21]:  # PLR6201
            pass
