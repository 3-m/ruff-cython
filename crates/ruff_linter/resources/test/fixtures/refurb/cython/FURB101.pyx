# FURB101: read-whole-file
# Python case
with open("file.txt") as f:  # FURB101
    x = f.read()

with open("file.txt", "rb") as f:  # FURB101
    x = f.read()


# Cython cdef case
cdef read_python_file():
    with open("file.txt") as f:  # FURB101
        x = f.read()

cdef read_binary_file():
    with open("file.txt", "rb") as f:  # FURB101
        x = f.read()


# Cython cpdef case
cpdef read_python_cpdef():
    with open("file.txt") as f:  # FURB101
        x = f.read()


# Cython cdef class case
cdef class FileReader:
    def read_file(self):
        with open("file.txt") as f:  # FURB101
            x = f.read()
        return x
