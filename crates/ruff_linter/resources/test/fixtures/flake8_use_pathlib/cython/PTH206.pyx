# PTH206: str.split(os.sep)
import os
from os import sep

path = "foo/bar"

# Python pattern
path.split(os.sep)  # PTH206
"foo/bar/".split(os.sep)  # PTH206

# Cython context
cdef void test_sep_split():
    cdef str path = "foo/bar"
    path.split(os.sep)  # PTH206
    "foo/bar/".split(os.sep)  # PTH206

cpdef list test_sep_split_cpdef(str path):
    return path.split(os.sep)  # PTH206

# cdef class with method using split(os.sep)
cdef class PathSplitter:
    def split_path(self, path):
        return path.split(os.sep)  # PTH206

# Should NOT trigger: has maxsplit parameter
path.split(os.sep, 1)
