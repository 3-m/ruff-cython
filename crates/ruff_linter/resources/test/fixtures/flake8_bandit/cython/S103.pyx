# bad-file-permissions in various contexts

import os

# Python baseline
def py_fn():
    os.chmod("/etc/passwd", 0o777)  # S103

# cdef function
cdef void c_fn():
    os.chmod("/etc/passwd", 0o777)  # S103

# cpdef function
cpdef void cp_fn():
    os.chmod("/etc/passwd", 0o777)  # S103

# cdef class with method
cdef class MyClass:
    def method(self):
        os.chmod("/etc/passwd", 0o777)  # S103

# Negative
def ok_fn():
    os.chmod("/etc/passwd", 0o644)
