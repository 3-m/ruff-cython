# Python pattern that triggers PTH115
import os
from pathlib import Path

p = "/foo"
os.readlink(p)  # PTH115

# Cython context: in a cdef function
cdef void test_readlink():
    cdef str p = "/foo"
    os.readlink(p)  # PTH115

# Cython pattern in cpdef function
cpdef object test_readlink_cpdef(str p):
    return os.readlink(p)  # PTH115

# Cython pattern in cdef class
cdef class LinkResolver:
    def resolve(self, str p):
        return os.readlink(p)  # PTH115

# Should NOT trigger: has dir_fd parameter
os.readlink(p, dir_fd=1)

cdef void test_readlink_with_dirfd():
    cdef str p = "/foo"
    os.readlink(p, dir_fd=1)
