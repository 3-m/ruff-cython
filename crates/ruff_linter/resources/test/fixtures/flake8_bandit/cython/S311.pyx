# suspicious-non-cryptographic-random usage in various contexts

import random

# Python baseline
def py_fn():
    random.random()  # S311

# cdef function
cdef void c_fn():
    random.random()  # S311

# cpdef function
cpdef void cp_fn():
    random.random()  # S311

# cdef class with method
cdef class MyClass:
    def method(self):
        random.random()  # S311

# Negative
def ok_fn():
    random.SystemRandom()
