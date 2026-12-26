# Test: PLW1514 - unspecified-encoding
# Python cases that should fire
import io
from pathlib import Path

# Missing encoding - should fire
open("test.txt")  # PLW1514
io.TextIOWrapper(io.FileIO("test.txt"))  # PLW1514
Path("test.txt").open()  # PLW1514
Path("test.txt").read_text()  # PLW1514

# Cython context: in a cdef function
cdef str read_file_c():
    return open("test.txt").read()  # PLW1514

# Cython: function with default arg
cpdef str read_file_cpdef(str filename = "test.txt"):
    return open(filename).read()  # PLW1514

# Cython: cdef class method
cdef class FileReader:
    def read_def(self):
        return open("test.txt").read()  # PLW1514
    
    cpdef void read_cpdef(self):
        cdef object content
        content = open("test.txt").read()  # PLW1514

# Non-errors - should not fire
open("test.txt", encoding="utf-8")
open("test.bin", "wb")
Path("test.txt").open(encoding="utf-8")
