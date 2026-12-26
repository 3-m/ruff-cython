# start-process-with-no-shell in various contexts

import os

# Python baseline
def py_fn():
    os.execv("ls", ["ls"])  # S606

# cdef function
cdef void c_fn():
    os.execv("ls", ["ls"])  # S606

# cpdef function
cpdef void cp_fn():
    os.execv("ls", ["ls"])  # S606

# cdef class with method
cdef class MyClass:
    def method(self):
        os.execv("ls", ["ls"])  # S606

# Negative
def ok_fn():
    x = 1
