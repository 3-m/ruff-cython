# unix-command-wildcard-injection in various contexts

import os

# Python baseline
def py_fn():
    os.system("chmod +w foo*")  # S609

# cdef function
cdef void c_fn():
    os.system("chmod +w foo*")  # S609

# cpdef function
cpdef void cp_fn():
    os.system("chmod +w foo*")  # S609

# cdef class with method
cdef class MyClass:
    def method(self):
        os.system("chmod +w foo*")  # S609

# Negative
def ok_fn():
    os.system("chmod +w foo")
