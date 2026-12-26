# PTH122: os.path.splitext
import os.path
from pathlib import Path

p = "file.txt"
os.path.splitext(p)  # PTH122

cdef void test_splitext():
    cdef str p = "file.txt"
    os.path.splitext(p)  # PTH122

cpdef tuple test_splitext_cpdef(str p):
    return os.path.splitext(p)  # PTH122

# Cython pattern in cdef class
cdef class ExtensionExtractor:
    def extract(self, str p):
        return os.path.splitext(p)  # PTH122

# Negative case: using pathlib instead
path = Path(p)
stem = path.stem
suffix = path.suffix
