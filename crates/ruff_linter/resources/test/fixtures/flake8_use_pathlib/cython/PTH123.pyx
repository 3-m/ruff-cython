# PTH123: builtin open
from pathlib import Path

p = "file.txt"
open(p)  # PTH123

cdef void test_open():
    cdef str p = "file.txt"
    open(p)  # PTH123

cpdef object test_open_cpdef(str p):
    return open(p)  # PTH123

# Cython pattern in cdef class
cdef class FileOpener:
    def open(self, str p):
        return open(p)  # PTH123

# Read-only, closefd=True cases
open(p, "r")  # PTH123
open(p, "r", -1)  # PTH123
open(p, "r", -1, None, None, None, True, None)  # PTH123

# Negative case: using pathlib instead
path = Path(p)
with path.open() as f:
    content = f.read()
