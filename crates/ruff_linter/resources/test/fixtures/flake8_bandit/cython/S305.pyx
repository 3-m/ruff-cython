# suspicious-insecure-cipher-mode-usage in various contexts

from cryptography.hazmat.primitives.ciphers import modes

# Python baseline
def py_fn():
    modes.ECB()  # S305

# cdef function
cdef void c_fn():
    modes.ECB()  # S305

# cpdef function
cpdef void cp_fn():
    modes.ECB()  # S305

# cdef class with method
cdef class MyClass:
    def method(self):
        modes.ECB()  # S305

# Negative
def ok_fn():
    x = 1
