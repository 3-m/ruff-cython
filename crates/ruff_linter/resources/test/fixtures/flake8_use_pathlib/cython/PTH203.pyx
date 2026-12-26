# PTH203: os.path.getatime
import os.path
from pathlib import Path

filename = "filename"
os.path.getatime("filename")  # PTH203
os.path.getatime(filename)  # PTH203

cdef void test_getatime():
    cdef str filename = "filename"
    os.path.getatime("filename")  # PTH203
    os.path.getatime(filename)  # PTH203

cpdef float test_getatime_cpdef(str filename):
    return os.path.getatime(filename)  # PTH203

# Cython pattern in cdef class
cdef class TimeGetter:
    def get(self, str filename):
        return os.path.getatime(filename)  # PTH203

# Negative case: using pathlib instead
path = Path(filename)
atime = path.stat().st_atime
