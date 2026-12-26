# PTH121: os.path.samefile
import os.path
from pathlib import Path

p1 = "/foo"
p2 = "/bar"
os.path.samefile(p1, p2)  # PTH121

cdef void test_samefile():
    cdef str p1 = "/foo"
    cdef str p2 = "/bar"
    os.path.samefile(p1, p2)  # PTH121

cpdef bint test_samefile_cpdef(str p1, str p2):
    return os.path.samefile(p1, p2)  # PTH121

# Cython pattern in cdef class
cdef class FileComparator:
    def compare(self, str p1, str p2):
        return os.path.samefile(p1, p2)  # PTH121

# Negative case: using pathlib instead
path1 = Path(p1)
path2 = Path(p2)
same = path1.samefile(path2)
