# tarfile-unsafe-members in various contexts

import tarfile

# Python baseline
def py_fn():
    tarfile.extractall(path="out")  # S202

# cdef function
cdef void c_fn():
    tarfile.extractall(path="out")  # S202

# cpdef function
cpdef void cp_fn():
    tarfile.extractall(path="out")  # S202

# cdef class with method
cdef class MyClass:
    def method(self):
        tarfile.extractall(path="out")  # S202

# Negative
def ok_fn():
    tarfile.extractall(path="out", filter="data")
