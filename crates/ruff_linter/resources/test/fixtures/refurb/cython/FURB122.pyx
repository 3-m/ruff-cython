# FURB122: for-loop-writes - Prefer writelines() instead of for loop with write()
from pathlib import Path

# Cython cdef function
cdef void write_cdef():
    lines = ["cdef_line 1", "cdef_line 2"]
    with open("cdef_file", "w") as f:
        for line in lines:  # FURB122
            f.write(line)

# Negative case - no write call
cdef void no_write():
    lines = ["line 1", "line 2"]
    with open("file", "w") as f:
        for line in lines:
            print(line)

# Cython cpdef function
cpdef void write_cpdef():
    lines_cpdef = ["cpdef_line 1", "cpdef_line 2"]
    with open("cpdef_file", "w") as f:
        for line in lines_cpdef:  # FURB122
            f.write(line)

# Cython cdef class with def method
cdef class FileHandler:
    def write_lines(self):
        lines_method = ["method_line 1", "method_line 2"]
        with open("method_file", "w") as f:
            for line in lines_method:  # FURB122
                f.write(line)
