# FURB103: write-whole-file
# Python case
with open("file.txt", "w") as f:  # FURB103
    f.write("data")

with open("file.txt", "wb") as f:  # FURB103
    f.write(b"data")


# Cython cdef case
cdef write_python_file():
    with open("file.txt", "w") as f:  # FURB103
        f.write("data")

cdef write_binary_file():
    with open("file.txt", "wb") as f:  # FURB103
        f.write(b"data")


# Cython cpdef case
cpdef write_python_cpdef():
    with open("file.txt", "w") as f:  # FURB103
        f.write("data")


# Cython cdef class case
cdef class FileWriter:
    def write_file(self):
        with open("file.txt", "w") as f:  # FURB103
            f.write("data")
        return None
