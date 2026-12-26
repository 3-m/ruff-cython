# start-process-with-a-shell in various contexts

import os

# Python baseline
def py_fn():
    os.system("ls")  # S605

# cdef function
cdef void c_fn():
    os.system("ls")  # S605

# cpdef function
cpdef void cp_fn():
    os.system("ls")  # S605

# cdef class with method
cdef class MyClass:
    def method(self):
        os.system("ls")  # S605

# Negative
def ok_fn():
    x = 1
