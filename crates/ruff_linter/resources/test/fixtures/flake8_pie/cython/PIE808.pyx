# Python baseline: unnecessary range start
for i in range(0, 5):  # PIE808
    pass

# cdef function: range with unnecessary 0 start
cdef int sum_from_zero():
    cdef int total = 0
    cdef int i
    for i in range(0, 10):  # PIE808
        total += i
    return total

# Negative: range with step (should not fire - has 3 args)
for j in range(0, 10, 2):
    pass

# Negative: range without explicit 0 start (should not fire)
for k in range(5):
    pass

# cdef function: range(0, 1) should fire
cdef void iterate_once():
    cdef int x
    for x in range(0, 1):  # PIE808
        print(x)

# cpdef function
cpdef int cp_sum():
    cdef int i
    cdef int total = 0
    for i in range(0, 5):  # PIE808
        total += i
    return total

# cdef class - range patterns can appear in methods
cdef class CythonClass:
    def check_range(self):
        cdef int x
        for x in range(0, 3):  # PIE808
            pass
        return x

