# PTH120: os.path.dirname
import os.path
from pathlib import Path

p = "/foo/bar"
os.path.dirname(p)  # PTH120

cdef void test_dirname():
    cdef str p = "/foo/bar"
    os.path.dirname(p)  # PTH120

cpdef str test_dirname_cpdef(str p):
    return os.path.dirname(p)  # PTH120

# Cython pattern in cdef class
cdef class ParentExtractor:
    def extract(self, str p):
        return os.path.dirname(p)  # PTH120

# Negative case: using pathlib instead
path = Path(p)
parent = path.parent
