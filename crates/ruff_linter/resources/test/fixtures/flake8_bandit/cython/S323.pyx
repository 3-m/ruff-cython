# suspicious-unverified-context-usage in various contexts

import ssl

# Python baseline
def py_fn():
    ssl._create_unverified_context()  # S323

# cdef function
cdef void c_fn():
    ssl._create_unverified_context()  # S323

# cpdef function
cpdef void cp_fn():
    ssl._create_unverified_context()  # S323

# cdef class with method
cdef class MyClass:
    def method(self):
        ssl._create_unverified_context()  # S323

# Negative
def ok_fn():
    ssl.create_default_context()
