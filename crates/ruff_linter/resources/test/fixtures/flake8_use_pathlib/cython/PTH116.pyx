# Python pattern that triggers PTH116
import os
from pathlib import Path

p = "/foo"
os.stat(p)  # PTH116

# Cython context: in a cdef function
cdef void test_stat():
    cdef str p = "/foo"
    os.stat(p)  # PTH116

# Cython pattern in cpdef function
cpdef object test_stat_cpdef(str p):
    return os.stat(p)  # PTH116

# Cython pattern in cdef class
cdef class StatChecker:
    def check(self, str p):
        return os.stat(p)  # PTH116

# Should NOT trigger: has dir_fd parameter
os.stat(p, dir_fd=1)

# Should NOT trigger: integer argument (not a string path)
os.stat(1)
