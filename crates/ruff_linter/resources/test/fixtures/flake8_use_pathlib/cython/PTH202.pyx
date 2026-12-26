# PTH202: os.path.getsize
import os.path
from pathlib import Path

filename = "filename"
os.path.getsize("filename")  # PTH202
os.path.getsize(filename)  # PTH202

cdef void test_getsize():
    cdef str filename = "filename"
    os.path.getsize("filename")  # PTH202
    os.path.getsize(filename)  # PTH202

cpdef int test_getsize_cpdef(str filename):
    return os.path.getsize(filename)  # PTH202

# Cython pattern in cdef class
cdef class SizeGetter:
    def get(self, str filename):
        return os.path.getsize(filename)  # PTH202

# Negative case: using pathlib instead
path = Path(filename)
size = path.stat().st_size
