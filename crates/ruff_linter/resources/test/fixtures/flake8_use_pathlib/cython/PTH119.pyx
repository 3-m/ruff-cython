# PTH119: os.path.basename
import os.path
from pathlib import Path

p = "/foo/bar"
os.path.basename(p)  # PTH119

cdef void test_basename():
    cdef str p = "/foo/bar"
    os.path.basename(p)  # PTH119

cpdef str test_basename_cpdef(str p):
    return os.path.basename(p)  # PTH119

# Cython pattern in cdef class
cdef class NameExtractor:
    def extract(self, str p):
        return os.path.basename(p)  # PTH119

# Negative case: using pathlib instead
path = Path(p)
name = path.name
